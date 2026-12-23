//! ポインター、キーの処理。クリック、長押し、スクロールの始まり、フォーカスを判断する。

use std::collections::HashMap;

use serde_json::{Value, json};
use velix_platform::{
	Cursor, Event, JsEngine, KeyEvent, NodeId, Platform, Point, PointerButton, PointerEvent,
	PointerKind, PointerPhase, Rect, Role, TextSystem, Time,
};

use crate::css::style::{Display, Position};
use crate::engine::Engine;
use crate::hit::{hit, screen_rect, scroll_range};
use crate::scroll::{Drag, Scrolling};
use crate::semantics::{has_role, is_operable, is_pressable};
use crate::text_input::Caret;
use crate::tree::{Node, Tree};

/// 指がこれより動いたら、押す操作ではなくスクロールとみなす。
const TOUCH_SLOP: f32 = 8.0;
/// 長押しと判断するまでの時間。
const LONG_PRESS: Time = 500.0;
/// 連続した2回の押下をダブルクリックとみなす時間。
const DOUBLE_CLICK: Time = 400.0;

/// 入力の途中の状態。
#[derive(Default)]
pub struct Input {
	/// 押している点。
	presses: HashMap<u64, Press>,
	/// マウスの位置。画面が変わったときにホバーを調べ直す。
	pub mouse: Option<Point>,
	pub scrolling: Scrolling,
	cursor: Cursor,
	last_click: Option<(NodeId, Time)>,
	/// 次の配置の後に、フォーカスした要素が見える位置へスクロールするか。
	pub reveal_focus: bool,
	/// 次の配置の後に、キャレットが見えるまで欄と祖先をスクロールするか。
	pub reveal_caret: bool,
	pub caret: Caret,
}

/// 押している1点。
struct Press {
	target: NodeId,
	start: Point,
	/// OS から中断の座標が届かない場合に備え、最後の入力を保存する。
	last: PointerEvent,
	last_time: Time,
	/// 離したときにクリックになるか。
	clicks: bool,
	/// 長押しと判断する時刻。
	long_press: Option<Time>,
	/// スクロールに切り替えた後の、動かす要素と向き。
	scrolls: Option<Drag>,
	velocity: Point,
	/// 文字の選択を広げている入力欄。
	selecting: Option<NodeId>,
}

impl Input {
	/// 次に処理が必要な時刻を返す。
	pub fn next_wake(&self) -> Option<Time> {
		let presses = self.presses.values().filter_map(|press| press.long_press);

		presses
			.chain(self.caret.next_blink())
			.chain(self.scrolling.next_wake())
			.reduce(f64::min)
	}

	/// キャレットを見せるかを返す。
	pub fn caret_visible(&self, now: Time) -> bool {
		self.caret.visible(now)
	}
}

/// ポインターのイベントをSDKの形にする。
fn pointer_payload(tree: &Tree, target: NodeId, event: &PointerEvent) -> Value {
	// 通知の処理中に消えた要素は、大きさを 0 として扱う。
	let bounds = (tree.get(target).is_some())
		.then(|| screen_rect(tree, target))
		.unwrap_or_default();

	json!({
		"pointerId": event.id,
		"pointerType": match event.kind {
			PointerKind::Mouse => "mouse",
			PointerKind::Touch => "touch",
			PointerKind::Pen => "pen",
		},
		"x": event.x,
		"y": event.y,
		"offsetX": event.x - bounds.x,
		"offsetY": event.y - bounds.y,
		"width": bounds.width,
		"height": bounds.height,
		"button": match event.button {
			PointerButton::Primary => 0,
			PointerButton::Middle => 1,
			PointerButton::Secondary => 2,
		},
	})
}

/// ポインターの最新位置を共通の論理座標として取り出す。
fn position(event: &PointerEvent) -> Point {
	Point {
		x: event.x,
		y: event.y,
	}
}

/// 位置だけのイベントを作る。
fn point_payload(point: Point) -> Value {
	json!({ "x": point.x, "y": point.y })
}

/// クリックできる要素を、自分から祖先の順に探す。
fn focus_target(tree: &Tree, id: NodeId) -> Option<NodeId> {
	tree.path(id).find(|id| is_focusable(tree, *id))
}

/// フォーカスを受け取れる要素かを返す。
fn is_focusable(tree: &Tree, id: NodeId) -> bool {
	let node = &tree.nodes[&id];

	has_role(node, is_operable) && !node.is_disabled()
}

/// 使えない指定のある要素か、その中かを返す。
pub(crate) fn is_disabled(tree: &Tree, id: NodeId) -> bool {
	tree.path(id).any(|id| tree.nodes[&id].is_disabled())
}

/// 入力の途中で対象を削除したり、親ごと隠したり、無効にしたり、根を替えた場合を除く。
fn input_available(tree: &Tree, id: NodeId) -> bool {
	tree.is_shown(id)
		&& tree.get(id).is_some_and(|node| !node.style.text.hidden)
		&& tree.path(id).all(|ancestor| {
			let node = &tree.nodes[&ancestor];

			!node.is_disabled() && node.style.layout.display != Display::None
		})
}

impl<P: Platform, J: JsEngine, T: TextSystem> Engine<P, J, T> {
	/// OS の戻る操作をキーボードと同じ経路へ渡す。押下を処理したかどうかを返す。
	pub fn go_back(&mut self) -> bool {
		let event = |down| {
			Event::Key(KeyEvent {
				down,
				key: "GoBack".into(),
				code: "BrowserBack".into(),
				repeat: false,
				modifiers: Default::default(),
			})
		};
		let handled = self.handle(event(true));

		self.handle(event(false));
		handled
	}

	/// OS の戻る操作を始められる画面を返す。非表示、無効、切り離された画面は対象外。
	pub fn back_target(&self) -> Option<NodeId> {
		(self.tree.back_targets.iter().rev().copied()).find(|id| input_available(&self.tree, *id))
	}

	/// ポインターのイベントを処理し、要素の上なら `true` を返す。
	pub(crate) fn pointer(&mut self, event: PointerEvent) -> bool {
		let point = position(&event);

		if event.kind == PointerKind::Mouse {
			self.input.mouse = (event.phase != PointerPhase::Leave).then_some(point);
			self.update_hover();
		}

		match event.phase {
			PointerPhase::Down => self.pointer_down(event, point),
			PointerPhase::Move => self.pointer_move(event, point),
			PointerPhase::Up => self.pointer_up(event, point),
			PointerPhase::Cancel => self.pointer_cancel(event),
			PointerPhase::Leave => true,
		}
	}

	/// 押し始めを処理する。
	fn pointer_down(&mut self, event: PointerEvent, point: Point) -> bool {
		let now = self.platform.now();

		// ホストが終了を通知する前に番号を再利用しても、前の要素に押下状態を残さない。
		if let Some(previous) = self.input.presses.get(&event.id) {
			self.pointer_cancel(previous.last);
		}

		self.update_layout(now);
		self.stop_scroll();
		let Some(target) = hit(&self.tree, point) else {
			return false;
		};

		self.hold_pull(target);
		let enabled = !is_disabled(&self.tree, target);
		let primary = event.button == PointerButton::Primary;
		let press = Press {
			target,
			start: point,
			last: event,
			last_time: now,
			clicks: primary && enabled,
			long_press: (primary && enabled).then_some(now + LONG_PRESS),
			scrolls: None,
			velocity: Point::default(),
			selecting: None,
		};

		self.input.presses.insert(event.id, press);
		self.set_active(event.id, (primary && enabled).then_some(target));

		// 指ではスクロールかもしれないので、離すまでフォーカスを動かさない。
		if event.kind != PointerKind::Touch && primary && enabled {
			self.focus(focus_target(&self.tree, target), false);
			self.press_text(event.id, target, point, now);
		}

		if enabled {
			self.emit(
				target,
				"pointerdown",
				pointer_payload(&self.tree, target, &event),
			);
		}

		true
	}

	/// マウスで入力欄を押したときに、キャレットを置くか単語を選ぶ。
	fn press_text(&mut self, pointer: u64, target: NodeId, point: Point, now: Time) {
		if self.tree.interaction.focus != Some(target) || !self.tree.nodes[&target].is_text_field()
		{
			return;
		}

		let double =
			(self.input.last_click).is_some_and(|(id, at)| id == target && now - at < DOUBLE_CLICK);

		self.place_caret(target, point, false);

		if double {
			self.select_word(target);
		} else if let Some(press) = self.input.presses.get_mut(&pointer) {
			press.selecting = Some(target);
		}
	}

	/// 動きを処理する。
	fn pointer_move(&mut self, event: PointerEvent, point: Point) -> bool {
		let now = self.platform.now();
		let Some(press) = self.input.presses.get_mut(&event.id) else {
			let target = hit(&self.tree, point);

			return match target {
				Some(target) if !is_disabled(&self.tree, target) => {
					self.emit(
						target,
						"pointermove",
						pointer_payload(&self.tree, target, &event),
					);
					true
				}
				target => target.is_some(),
			};
		};
		let (target, selecting) = (press.target, press.selecting);
		let delta = Point {
			x: press.last.x - point.x,
			y: press.last.y - point.y,
		};
		let travel = Point {
			x: press.start.x - point.x,
			y: press.start.y - point.y,
		};
		let distance = travel.x.hypot(travel.y);

		if distance > TOUCH_SLOP {
			press.long_press = None;
		}

		let starts =
			event.kind == PointerKind::Touch && press.scrolls.is_none() && distance > TOUCH_SLOP;

		// スライダーの上のドラッグは、値の変更に使う。
		let slides =
			(self.tree.get(target)).is_some_and(|node| has_role(node, |role| role == Role::Slider));

		let drag = (starts && !slides)
			.then(|| self.scroll_start(target, travel))
			.flatten();

		if let Some(drag) = drag {
			self.start_scroll(&event, drag);
		}

		let Some(press) = self.input.presses.get_mut(&event.id) else {
			return true;
		};

		if let Some(drag) = press.scrolls {
			let delta = drag.axis.mask(delta);
			let elapsed = (now - press.last_time).max(1.0) as f32;
			// 直前までの速さと混ぜて、細かい揺れをならす。
			let mix = |old: f32, delta: f32| old * 0.4 + delta / elapsed * 0.6;

			press.velocity = Point {
				x: mix(press.velocity.x, delta.x),
				y: mix(press.velocity.y, delta.y),
			};
			(press.last, press.last_time) = (event, now);
			self.drag_scroll(drag.target, delta);
			return true;
		}

		press.last = event;

		if let Some(input) = selecting {
			self.place_caret(input, point, true);
		}

		if self.tree.get(target).is_some() && !is_disabled(&self.tree, target) {
			self.emit(
				target,
				"pointermove",
				pointer_payload(&self.tree, target, &event),
			);
		}

		true
	}

	/// 押す操作を取り消し、スクロールに切り替える。
	fn start_scroll(&mut self, event: &PointerEvent, drag: Drag) {
		let Some(press) = self.input.presses.get_mut(&event.id) else {
			return;
		};

		(press.scrolls, press.clicks, press.long_press) = (Some(drag), false, None);
		let target = press.target;

		self.set_active(event.id, None);
		self.emit(
			target,
			"pointercancel",
			pointer_payload(&self.tree, target, event),
		);
	}

	/// 離したときの処理をする。
	fn pointer_up(&mut self, event: PointerEvent, point: Point) -> bool {
		let Some(press) = self.input.presses.remove(&event.id) else {
			return false;
		};

		self.set_active(event.id, None);
		let now = self.platform.now();

		if let Some(drag) = press.scrolls {
			// 指を止めてから離したら、慣性を付けない。
			let velocity = match now - press.last_time < 60.0 {
				true => press.velocity,
				false => Point::default(),
			};

			self.throw_scroll(drag.target, velocity);
			return true;
		}

		self.release_pull(Point::default());

		self.refresh_input_focus();

		if !input_available(&self.tree, press.target) {
			return true;
		}

		self.emit(
			press.target,
			"pointerup",
			pointer_payload(&self.tree, press.target, &event),
		);

		if !press.clicks {
			return true;
		}

		self.refresh_input_focus();

		if !input_available(&self.tree, press.target) {
			return true;
		}

		// 押した要素と離した要素の、共通の祖先がクリックを受ける。
		let released = hit(&self.tree, point);
		let path: Vec<NodeId> = released.map_or(Vec::new(), |id| self.tree.path(id).collect());
		let common = self.tree.path(press.target).find(|id| path.contains(id));

		if let Some(target) = common {
			if event.kind == PointerKind::Touch {
				let focus = focus_target(&self.tree, target);

				self.focus(focus, false);
				self.refresh_input_focus();

				if !input_available(&self.tree, target) {
					return true;
				}

				// フォーカスの通知の中で、アプリが消していることがある。
				if focus == Some(target) && self.tree.get(target).is_some_and(Node::is_text_field) {
					self.place_caret(target, point, false);
				}
			}

			self.input.last_click = Some((target, now));
			self.emit(target, "click", point_payload(point));
		}

		true
	}

	/// システムに取られた操作を終える。
	fn pointer_cancel(&mut self, event: PointerEvent) -> bool {
		let Some(press) = self.input.presses.remove(&event.id) else {
			return false;
		};

		self.set_active(event.id, None);
		self.release_pull(Point::default());

		if press.scrolls.is_none() && self.tree.get(press.target).is_some() {
			let payload = pointer_payload(&self.tree, press.target, &event);

			self.emit(press.target, "pointercancel", payload);
		}

		true
	}

	/// 時刻になった長押しとキャレットの点滅を処理する。
	pub(crate) fn input_wake(&mut self, now: Time) {
		let mut targets = Vec::new();

		for press in self.input.presses.values_mut() {
			if press.long_press.is_some_and(|at| at <= now) {
				press.long_press = None;
				press.clicks = false;
				targets.push((press.target, position(&press.last)));
			}
		}

		for (target, point) in targets {
			self.refresh_input_focus();

			if input_available(&self.tree, target) {
				self.emit(target, "longpress", point_payload(point));
			}
		}

		self.wake_bars(now);

		if self.input.caret.blink(now) {
			self.dirty = true;
		}
	}

	/// フォーカスを失ったとき、離した通知の届かない指も番号順に一度だけ取り消す。
	pub(crate) fn cancel_pointers(&mut self) {
		self.stop_scroll();
		let mut last: Vec<_> = self
			.input
			.presses
			.values()
			.map(|press| press.last)
			.collect();

		last.sort_unstable_by_key(|event| event.id);

		for event in last {
			self.pointer_cancel(event);
		}
	}

	/// 対象の指だけを更新する。ほかの指が同じ要素を押していれば表示が変わらない。
	fn set_active(&mut self, pointer: u64, id: Option<NodeId>) {
		let active = &mut self.tree.interaction.active;
		let old = match id {
			Some(id) => active.insert(pointer, id),
			None => active.remove(&pointer),
		};

		self.mark_changed_state(old, id);
	}

	/// マウスの下の要素を調べ直し、ホバーとカーソルを変える。
	fn update_hover(&mut self) {
		let id = self.input.mouse.and_then(|point| hit(&self.tree, point));
		let old = std::mem::replace(&mut self.tree.interaction.hover, id);

		self.mark_changed_state(old, id);
		let cursor = id.and_then(|id| self.tree.nodes[&id].style.text.cursor);
		let cursor = cursor.unwrap_or_default();

		if cursor != self.input.cursor {
			self.input.cursor = cursor;
			self.platform.set_cursor(cursor);
		}
	}

	/// 状態が変わった要素のスタイルに印を付ける。両方の祖先に含まれる要素は変わらない。
	pub(crate) fn mark_changed_state(&mut self, old: Option<NodeId>, new: Option<NodeId>) {
		if old == new {
			return;
		}

		let path = |id: Option<NodeId>| -> Vec<NodeId> {
			id.map_or(Vec::new(), |id| self.tree.path(id).collect())
		};
		let (a, b) = (path(old), path(new));
		let top = |from: &[NodeId], other: &[NodeId]| {
			from.iter()
				.take_while(|id| !other.contains(id))
				.last()
				.copied()
		};
		let changed = [top(&a, &b), top(&b, &a)];

		// 子が入れ替わらなくても、`old` と `new` 自身は変わりうる。
		for id in changed.into_iter().chain([old, new]).flatten() {
			self.tree.mark_restyle(id);
		}
	}

	/// 切り替え前の画面や無効になった要素がキー入力を受け続けないようにする。
	fn release_hidden_focus(&mut self) {
		let Some(id) = self.tree.interaction.focus else {
			return;
		};

		if !input_available(&self.tree, id) {
			self.focus(None, false);
		}
	}

	/// 保存やイベントで表示が変わり、描画より先に次のキーが届いたときにも更新する。
	pub(crate) fn refresh_input_focus(&mut self) {
		if !self.tree.restyle.is_empty() || self.tree.needs_layout {
			self.update_layout(self.platform.now());
		}

		self.release_hidden_focus();
	}

	/// 配置の後に、ホバーと、フォーカスした要素の位置を合わせる。
	pub(crate) fn after_layout(&mut self) {
		self.release_hidden_focus();

		if std::mem::take(&mut self.input.reveal_focus)
			&& let Some(id) = self.tree.interaction.focus
		{
			self.reveal(id);
		}

		if self.input.presses.is_empty() {
			self.update_hover();
		}

		self.update_text_input();
	}

	/// 要素が見えるように、祖先をスクロールする。
	fn reveal(&mut self, id: NodeId) {
		self.reveal_area(id, |engine, id| Some(screen_rect(&engine.tree, id)));
	}

	/// 要素の中の `area` が見えるように、祖先をスクロールする。祖先が動くたびに位置を求め直す。
	pub(crate) fn reveal_area(
		&mut self,
		id: NodeId,
		area: impl Fn(&mut Self, NodeId) -> Option<Rect>,
	) {
		let is_fixed = |id: &NodeId| self.tree.nodes[id].style.layout.position == Position::Fixed;
		// 画面に固定した要素より外側は、スクロールしても見え方が変わらない。
		let inside = self.tree.path(id).take_while(|id| !is_fixed(id)).count();

		for ancestor in self
			.tree
			.path(id)
			.take(inside + 1)
			.skip(1)
			.collect::<Vec<_>>()
		{
			// `scroll` の通知を受けたアプリが、消していることがある。
			if self.tree.get(id).is_none() || self.tree.get(ancestor).is_none() {
				return;
			}

			let range = scroll_range(&self.tree, ancestor, &self.viewport);

			if range == Point::default() {
				continue;
			}

			let Some(item) = area(self, id) else {
				return;
			};
			let view = screen_rect(&self.tree, ancestor);
			let is_root = Some(ancestor) == self.tree.root;
			let hidden = if is_root {
				self.viewport.keyboard_height
			} else {
				0.0
			};
			let shift = |start: f32, end: f32, from: f32, to: f32| match () {
				_ if start < from => start - from,
				_ if end > to => (end - to).min(start - from),
				_ => 0.0,
			};
			let by = Point {
				x: shift(item.x, item.right(), view.x, view.right()),
				y: shift(item.y, item.bottom(), view.y, view.bottom() - hidden),
			};

			self.scroll_node(ancestor, by);
		}
	}

	/// キーボードと支援技術からのボタン操作には現在の表示領域の中心を渡す。
	pub(crate) fn press_button(&mut self, id: NodeId) {
		if self
			.tree
			.get(id)
			.is_none_or(|node| !has_role(node, is_pressable))
			|| is_disabled(&self.tree, id)
		{
			return;
		}

		let rect = screen_rect(&self.tree, id);
		let center = Point {
			x: rect.x + rect.width / 2.0,
			y: rect.y + rect.height / 2.0,
		};

		self.emit(id, "click", point_payload(center));
	}

	/// キーを処理する。文字の編集はしない。使ったかを返す。
	pub(crate) fn key(&mut self, event: &KeyEvent) -> bool {
		self.refresh_input_focus();
		let mut target = self.tree.interaction.focus.or(self.tree.root);

		// 閉じる操作は、フォーカスが外にあっても一番手前の画面や重ねた部品へ届ける。
		if matches!(&*event.key, "Escape" | "GoBack")
			&& let Some(top) = self.back_target()
			&& !target.is_some_and(|id| self.tree.path(id).any(|node| node == top))
		{
			target = Some(top);
		}

		let payload = json!({
			"key": event.key,
			"code": event.code,
			"repeat": event.repeat,
			"shiftKey": event.modifiers.shift,
			"ctrlKey": event.modifiers.ctrl,
			"altKey": event.modifiers.alt,
			"metaKey": event.modifiers.meta,
		});
		let kind = if event.down { "keydown" } else { "keyup" };
		let id = target.unwrap_or(0);

		if self.emit(id, kind, payload) {
			return true;
		}

		// キー処理中の画面切り替えで、隠れたボタンに既定のクリックを送らない。
		self.refresh_input_focus();
		let focus = self.tree.interaction.focus;
		let is_button = focus.is_some_and(|id| {
			has_role(&self.tree.nodes[&id], is_pressable) && !is_disabled(&self.tree, id)
		});

		match &*event.key {
			"Tab" if event.down => self.move_focus(event.modifiers.shift),
			"Escape" if event.down && focus.is_some() => {
				self.focus(None, false);
				true
			}
			"Enter" | " " if is_button => {
				let id = focus.expect("確認済み");
				// DOMと同じく、Enterは押したとき、空白は離したときにクリックする。
				let clicks = (event.key == "Enter") == event.down && !event.repeat;

				if clicks {
					self.press_button(id);
				}

				true
			}
			_ => self.scroll_key(event),
		}
	}

	/// 次か前の要素へフォーカスを移す。移せる要素があったかを返す。
	fn move_focus(&mut self, backward: bool) -> bool {
		let mut order = Vec::new();
		let mut stack: Vec<NodeId> = self.tree.root.into_iter().collect();

		while let Some(id) = stack.pop() {
			let node = &self.tree.nodes[&id];

			if node.style.layout.display == Display::None || node.is_disabled() {
				continue;
			}

			if is_focusable(&self.tree, id) && !node.style.text.hidden {
				order.push(id);
			}

			stack.extend(node.children.iter().rev());
		}

		if backward {
			order.reverse();
		}

		let focus = self.tree.interaction.focus;
		let at = order.iter().position(|id| Some(*id) == focus);
		let next = at.map_or(0, |at| at + 1);
		// 端まで行ったら最初に戻る。
		let Some(id) = order.get(next).or(order.first()).copied() else {
			return false;
		};

		self.focus(Some(id), true);
		self.select_all_text(id);
		true
	}
}
