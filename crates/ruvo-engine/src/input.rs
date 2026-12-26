//! ポインター、キーの処理。クリック、長押し、スクロールの始まり、フォーカスを判断する。

mod gesture;

use std::collections::HashMap;

use ruvo_platform::{
	Cursor, Event, JsEngine, KeyEvent, NodeId, Platform, Point, PointerButton, PointerEvent,
	PointerKind, PointerPhase, Rect, Role, TextSelection, TextSystem, Time, WheelPhase,
};
use serde_json::{Value, json};

use crate::autoscroll;
use crate::containing::{ancestors, scrollers};
use crate::css::style::Display;
use crate::engine::Engine;
use crate::hit::{hit, hit_front, local_point, screen_rect, scroll_range};
use crate::script::Response;
use crate::scroll::{Drag, Scrolling, dismisses_keyboard};
use crate::selection::can_start_selection;
use crate::semantics::{has_role, is_operable, is_pressable, role_of};
use crate::text_input::Caret;
use crate::touch_edit::TouchEdit;
use crate::tree::{Node, Tree};

use gesture::Gesture;

/// 指がこれより動いたら、押す操作ではなくスクロールとみなす。
const TOUCH_SLOP: f32 = 8.0;
/// 長押しと判断するまでの時間。
const LONG_PRESS: Time = 500.0;
/// 自動スクロールの1回で進める時間の上限。描画が遅れても、大きく飛ばない。
const AUTO_SCROLL_STEP: Time = 64.0;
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
	/// 選択のドラッグで自動スクロールしている間の、前に進めた時刻。
	pub auto_scroll: Option<Time>,
	/// 最後のメニューを開く操作を、アプリが使ったか。
	menu_used: bool,
	/// 進行中の拡大と回転。
	gesture: Option<Gesture>,
	cursor: Cursor,
	last_click: Option<(NodeId, Time)>,
	/// 次の配置の後に、フォーカスした要素が見える位置へスクロールするか。
	pub reveal_focus: bool,
	/// 次の配置の後に、キャレットが見えるまで欄と祖先をスクロールするか。
	pub reveal_caret: bool,
	/// ホストに伝えた、表示した文字の選択範囲。
	pub reported_selection: Option<TextSelection>,
	/// 指で文字を選んでいる入力欄。
	pub touch_edit: Option<TouchEdit>,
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
	/// 動かすと広がる文字の選択。
	selecting: Option<Selecting>,
	/// 拡大と回転に使った指か。押す操作は既に取り消した。
	claimed: bool,
	/// アプリの要素が操作を受け持っているので、スクロールを始めない指か。
	held: bool,
}

/// 押したまま動かして広げる、文字の選択の種類。
#[derive(Clone, Copy)]
enum Selecting {
	/// 入力欄の中。
	Input(NodeId),
	/// 表示した文字。
	Text,
}

/// 選択のドラッグで動かす要素と速さ。
struct AutoScroll {
	target: NodeId,
	/// 1ミリ秒あたりのピクセル数。
	speed: Point,
	selecting: Selecting,
	/// 押している点の位置。
	point: Point,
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
	let (offset, width, height) = match tree.get(target) {
		Some(node) => {
			// 変形で潰れて逆にたどれないときは、変形前の位置から求める。
			let offset = local_point(tree, target, position(event)).unwrap_or_else(|| {
				let bounds = screen_rect(tree, target);

				Point {
					x: event.x - bounds.x,
					y: event.y - bounds.y,
				}
			});

			(offset, node.layout.rect.width, node.layout.rect.height)
		}
		None => (position(event), 0.0, 0.0),
	};

	json!({
		"pointerId": event.id,
		"pointerType": match event.kind {
			PointerKind::Mouse => "mouse",
			PointerKind::Touch => "touch",
			PointerKind::Pen => "pen",
		},
		"x": event.x,
		"y": event.y,
		"offsetX": offset.x,
		"offsetY": offset.y,
		"width": width,
		"height": height,
		"pressure": event.pen.pressure,
		"tiltX": event.pen.tilt_x,
		"tiltY": event.pen.tilt_y,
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
pub(crate) fn focus_target(tree: &Tree, id: NodeId) -> Option<NodeId> {
	tree.path(id).find(|id| is_focusable(tree, *id))
}

/// フォーカスを受け取れる要素かを返す。
fn is_focusable(tree: &Tree, id: NodeId) -> bool {
	let node = &tree.nodes[&id];
	let focusable = focusable(node).unwrap_or_else(|| has_role(node, is_operable));

	focusable && !node.is_disabled()
}

/// `focusable` の指定を返す。
fn focusable(node: &Node) -> Option<bool> {
	node.element()?.props.get("focusable")?.as_bool()
}

/// Enter と空白でクリックになる要素かを返す。フォーカスできると指定した要素も押せる。
fn is_key_pressable(node: &Node) -> bool {
	has_role(node, is_pressable) || focusable(node) == Some(true) && !node.is_text_field()
}

/// 使えない指定のある要素か、その中かを返す。
pub(crate) fn is_disabled(tree: &Tree, id: NodeId) -> bool {
	tree.path(id).any(|id| tree.nodes[&id].is_disabled())
}

/// 表示中で、配置の結果を持つ要素かを返す。
pub(crate) fn is_laid_out(tree: &Tree, id: NodeId) -> bool {
	tree.is_shown(id)
		&& (tree.path(id)).all(|id| tree.nodes[&id].style.layout.display != Display::None)
}

/// 入力の途中で対象を削除したり、親ごと隠したり、無効にしたり、根を替えた場合を除く。
pub(crate) fn input_available(tree: &Tree, id: NodeId) -> bool {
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

		// 要素のない所を押したときに、前の結果を残さない。
		self.input.menu_used = false;
		self.update_layout(now);
		let moving = self.moving_scrollers();

		self.stop_scroll();
		let Some(target) = hit(&self.tree, point) else {
			return false;
		};

		self.hold_pull(target);
		let enabled = !is_disabled(&self.tree, target);
		let primary = event.button == PointerButton::Primary;
		// 動いている一覧に指で触れたら、止めるだけで押す操作にしない。一覧の外は普段どおり押せる。
		let stops = event.kind == PointerKind::Touch
			&& scrollers(&self.tree, target).any(|id| moving.contains(&Some(id)));
		let pressable = primary && enabled && !stops;

		// 指ではスクロールかもしれないので、離すまで選択を残す。
		if event.kind != PointerKind::Touch && primary {
			self.clear_selection();
		}

		let press = Press {
			target,
			start: point,
			last: event,
			last_time: now,
			clicks: pressable,
			long_press: pressable
				.then(|| now + self.tree.long_press_delay(target).unwrap_or(LONG_PRESS)),
			scrolls: None,
			velocity: Point::default(),
			selecting: None,
			claimed: false,
			held: false,
		};

		self.input.presses.insert(event.id, press);
		self.set_active(&event, pressable.then_some(target));

		// 指ではスクロールかもしれないので、離すまでフォーカスを動かさない。
		if event.kind != PointerKind::Touch && primary && enabled {
			self.focus(focus_target(&self.tree, target), false);
			self.press_text(event.id, target, point, now);
		}

		if enabled {
			let payload = pointer_payload(&self.tree, target, &event);
			let held = self.emit(target, "pointerdown", payload);

			if let Some(press) = self.input.presses.get_mut(&event.id) {
				press.held = held;
			}
		}

		if pressable && self.tree.hears_press && self.tree.get(target).is_some() {
			let payload = pointer_payload(&self.tree, target, &event);

			self.emit(target, "pressin", payload);
		}

		if event.button == PointerButton::Secondary {
			self.open_menu(target, point);
		}

		if event.kind == PointerKind::Touch {
			self.start_touch_gesture();
		}

		true
	}

	/// メニューを開く操作を伝え、アプリの反応を返す。
	fn open_menu(&mut self, target: NodeId, point: Point) -> Response {
		self.refresh_input_focus();

		let response = match input_available(&self.tree, target) {
			true => self.deliver(target, "contextmenu", point_payload(point)),
			false => Response::Ignored,
		};

		self.input.menu_used = response == Response::Prevented;
		response
	}

	/// 最後の右クリックで、アプリがメニューを開いたかを返す。OSの標準のメニューを出すかの判断に使う。
	pub fn context_menu_used(&self) -> bool {
		self.input.menu_used
	}

	/// マウスで文字を押したときに、キャレットを置くか、選択を始めるか、単語を選ぶ。
	fn press_text(&mut self, pointer: u64, target: NodeId, point: Point, now: Time) {
		let double =
			(self.input.last_click).is_some_and(|(id, at)| id == target && now - at < DOUBLE_CLICK);

		if self.tree.interaction.focus != Some(target) || !self.tree.nodes[&target].is_text_field()
		{
			if self.start_selection(point, double)
				&& !double
				&& let Some(press) = self.input.presses.get_mut(&pointer)
			{
				press.selecting = Some(Selecting::Text);
			}

			return;
		}

		self.place_caret(target, point, false);

		if double {
			self.select_word(target);
		} else if let Some(press) = self.input.presses.get_mut(&pointer) {
			press.selecting = Some(Selecting::Input(target));
		}
	}

	/// 動きを処理する。
	fn pointer_move(&mut self, event: PointerEvent, point: Point) -> bool {
		if self.move_touch_gesture(&event) {
			return true;
		}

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

		let is_touch = event.kind == PointerKind::Touch;
		let starts = is_touch
			&& press.scrolls.is_none()
			&& selecting.is_none()
			&& !press.held
			&& distance > TOUCH_SLOP;

		// スクロールより先に、受け持つ要素があるかを尋ねる。
		let offered = starts && self.tree.has_responders;

		if offered && self.offer_move(&event, target) {
			return true;
		}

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

		if press.claimed {
			return true;
		}

		match selecting {
			// 長押しで選んだ単語が、指の小さな揺れで縮まないようにする。
			Some(Selecting::Input(input)) if !is_touch || distance > TOUCH_SLOP => {
				self.place_caret(input, point, true);
			}
			Some(Selecting::Text) if !is_touch || distance > TOUCH_SLOP => {
				self.extend_selection(point);
			}
			_ => {}
		}

		if self.input.auto_scroll.is_none() && self.next_auto_scroll().is_some() {
			self.input.auto_scroll = Some(now);
		}

		if !offered {
			self.offer_move(&event, target);
		}

		true
	}

	/// 動きを伝える。アプリの要素が操作を受け持ったら、押す操作とスクロールを止めて `true` を返す。
	fn offer_move(&mut self, event: &PointerEvent, target: NodeId) -> bool {
		if self.tree.get(target).is_none() || is_disabled(&self.tree, target) {
			return false;
		}

		let payload = pointer_payload(&self.tree, target, event);

		if !self.emit(target, "pointermove", payload) {
			return false;
		}

		let Some(press) = self.input.presses.get_mut(&event.id) else {
			return true;
		};

		press.last = *event;

		// 触れた時点で受け持っていた要素は、動かしても押す操作を続ける。
		if !press.held && self.tree.has_responders {
			(press.held, press.clicks, press.long_press) = (true, false, None);
			self.set_active(event, None);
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

		let claimed = press.claimed;

		self.set_active(event, None);

		// 中身を動かし始めたら、指定した一覧ではキーボードを閉じる。
		let dismisses = self
			.tree
			.path(drag.target)
			.any(|id| dismisses_keyboard(&self.tree, id));

		if dismisses && self.focused_input().is_some() {
			self.focus(None, false);
		}

		self.emit_position(drag.target, "scrollbegindrag");

		if claimed {
			return;
		}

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

		self.set_active(&event, None);
		self.end_touch_gesture(event.id);
		let now = self.platform.now();

		if let Some(drag) = press.scrolls {
			// 指を止めてから離したら、慣性を付けない。
			let velocity = match now - press.last_time < 60.0 {
				true => press.velocity,
				false => Point::default(),
			};

			self.emit_position(drag.target, "scrollenddrag");
			self.throw_scroll(drag.target, velocity);
			return true;
		}

		self.release_idle_pull();

		if press.claimed {
			return true;
		}

		self.refresh_input_focus();

		if !input_available(&self.tree, press.target) {
			// 途中で無効や非表示になった要素にも、ドラッグを終えられるよう取り消しを伝える。
			if !press.claimed && self.tree.get(press.target).is_some() {
				let payload = pointer_payload(&self.tree, press.target, &event);

				self.emit(press.target, "pointercancel", payload);
			}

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
		// 指が少しずれて離れても、`pressRetentionOffset` の中なら押した要素のクリックにする。
		let kept = self.tree.path(press.target).find(|id| {
			let Some(sides) = self.tree.nodes[id]
				.touch()
				.and_then(|touch| touch.retention)
			else {
				return false;
			};
			let at = local_point(&self.tree, *id, point);

			at.is_some_and(|at| self.tree.nodes[id].is_within(sides, at))
		});
		let common = self.tree.path(press.target).find(|id| path.contains(id));
		let common = kept.or(common);

		if let Some(target) = common {
			if event.kind == PointerKind::Touch {
				self.clear_selection();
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

	/// 触れている指がなくなったら、端より先へ引いた分を戻す。
	fn release_idle_pull(&mut self) {
		if self.input.presses.is_empty() {
			self.release_pull(Point::default());
		}
	}

	/// システムに取られた操作を終える。
	fn pointer_cancel(&mut self, event: PointerEvent) -> bool {
		let Some(press) = self.input.presses.remove(&event.id) else {
			return false;
		};

		self.set_active(&event, None);
		self.end_touch_gesture(event.id);
		self.release_idle_pull();

		if press.scrolls.is_none() && !press.claimed && self.tree.get(press.target).is_some() {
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
				let pointer = press.last.id;

				targets.push((pointer, press.target, position(&press.last)));
			}
		}

		for (pointer, target, point) in targets {
			// 長押しに使われなければ、ゆっくり押しただけなので、離したときにクリックにする。
			if self.long_press(pointer, target, point)
				&& let Some(press) = self.input.presses.get_mut(&pointer)
			{
				press.clicks = false;
			}
		}

		self.wake_bars(now);

		if self.input.caret.blink(now) {
			self.dirty = true;
		}
	}

	/// 長押しを伝え、使われなければメニューと文字の選択を順に試す。どれかに使われたかを返す。
	fn long_press(&mut self, pointer: u64, target: NodeId, point: Point) -> bool {
		self.refresh_input_focus();

		if !input_available(&self.tree, target) {
			return false;
		}

		let pressed = self.deliver(target, "longpress", point_payload(point));

		if pressed == Response::Prevented {
			return true;
		}

		// 指とペンの長押しは、マウスの右クリックと同じ操作として扱う。
		let is_mouse = (self.input.presses.get(&pointer))
			.is_some_and(|press| press.last.kind == PointerKind::Mouse);
		let menu = match is_mouse {
			true => Response::Ignored,
			false => self.open_menu(target, point),
		};

		if menu == Response::Prevented {
			return true;
		}

		let selected = self.select_by_long_press(pointer, point);

		selected || pressed == Response::Heard || menu == Response::Heard
	}

	/// 指の長押しで単語を選ぶ。そのまま動かすと選択を広げる。選択に使ったかを返す。
	fn select_by_long_press(&mut self, pointer: u64, point: Point) -> bool {
		let press = self.input.presses.get(&pointer);
		let is_touch = press.is_some_and(|press| press.last.kind == PointerKind::Touch);
		let target = press.map(|press| press.target);

		if is_touch
			&& let Some(target) = target
			&& self.select_input_word(target, point)
		{
			if self.touched_input() == Some(target)
				&& let Some(press) = self.input.presses.get_mut(&pointer)
			{
				press.selecting = Some(Selecting::Input(target));
			}

			return true;
		}

		if !is_touch || !self.platform.selects_text_by_touch() || !self.start_selection(point, true)
		{
			return false;
		}

		// 入力欄を編集したままだと、コピーの対象が決まらない。
		if self.focused_input().is_some() {
			self.focus(None, false);
		}

		if let Some(press) = self.input.presses.get_mut(&pointer) {
			press.selecting = Some(Selecting::Text);
		}

		true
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

		// トラックパッドの操作は、終わりの通知が届かないことがある。
		self.wheel_phase(WheelPhase::Ended);
		self.finish_gesture();
	}

	/// 対象の指だけを更新する。ほかの指が同じ要素を押していれば表示が変わらない。
	fn set_active(&mut self, event: &PointerEvent, id: Option<NodeId>) {
		let active = &mut self.tree.interaction.active;
		let old = match id {
			Some(id) => active.insert(event.id, id),
			None => active.remove(&event.id),
		};

		self.mark_changed_state(old, id);

		if let Some(old) = old.filter(|_| self.tree.hears_press) {
			let payload = pointer_payload(&self.tree, old, event);

			self.emit(old, "pressout", payload);
		}
	}

	/// マウスの下の要素を調べ直し、ホバーとカーソルを変える。
	fn update_hover(&mut self) {
		let found = (self.input.mouse).and_then(|point| hit_front(&self.tree, point));
		let id = found.as_ref().map(|hit| hit.id);
		let is_text =
			(found.and_then(|hit| hit.text)).is_some_and(|at| can_start_selection(&self.tree, at));
		let old = std::mem::replace(&mut self.tree.interaction.hover, id);

		self.mark_changed_state(old, id);
		self.report_hover(old, id);
		// 通知を受けたアプリが、消していることがある。
		let id = id.filter(|id| self.tree.get(*id).is_some());
		let cursor = id.and_then(|id| self.tree.nodes[&id].style.text.cursor);
		let cursor = cursor.unwrap_or(match is_text {
			true => Cursor::Text,
			false => Cursor::Default,
		});

		if cursor != self.input.cursor {
			self.input.cursor = cursor;
			self.platform.set_cursor(cursor);
		}
	}

	/// マウスが出入りした要素のうち、通知を求めたものへ伝える。
	fn report_hover(&mut self, old: Option<NodeId>, new: Option<NodeId>) {
		if old == new {
			return;
		}

		let path = |id: Option<NodeId>| -> Vec<NodeId> {
			id.map_or(Vec::new(), |id| self.tree.path(id).collect())
		};
		let (before, after) = (path(old), path(new));
		let hears = |id: &NodeId, names: [&str; 2]| {
			let element = self.tree.nodes[id].element();

			element.is_some_and(|element| names.iter().any(|name| element.flag(name)))
		};
		let left = (before.iter())
			.filter(|id| !after.contains(id) && hears(id, ["onPointerLeave", "onHoverOut"]))
			.map(|id| (*id, "pointerleave"));
		// 外側の要素から順に入る。
		let entered = (after.iter().rev())
			.filter(|id| !before.contains(id) && hears(id, ["onPointerEnter", "onHoverIn"]))
			.map(|id| (*id, "pointerenter"));
		let events: Vec<_> = left.chain(entered).collect();
		let at = self.input.mouse.unwrap_or_default();

		for (id, kind) in events {
			if self.tree.get(id).is_none() {
				continue;
			}

			let event = PointerEvent {
				id: 0,
				phase: PointerPhase::Move,
				kind: PointerKind::Mouse,
				button: PointerButton::Primary,
				x: at.x,
				y: at.y,
				modifiers: Default::default(),
				pen: Default::default(),
			};
			let payload = pointer_payload(&self.tree, id, &event);

			self.emit(id, kind, payload);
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
		self.return_focus();

		let Some(id) = self.tree.interaction.focus else {
			return;
		};

		if !input_available(&self.tree, id) {
			self.focus(None, false);
		}
	}

	/// フォーカスした要素が消えた範囲に残る、最初の操作できる要素へフォーカスを移す。
	fn return_focus(&mut self) {
		let Some(scope) = self.tree.focus_return.take() else {
			return;
		};

		// アプリが別の要素へ移していたら、そちらを残す。
		if self.tree.interaction.focus.is_some() || self.tree.get(scope).is_none() {
			return;
		}

		let mut stack = vec![scope];

		while let Some(id) = stack.pop() {
			if is_focusable(&self.tree, id) && input_available(&self.tree, id) {
				let by_keyboard = self.tree.interaction.focus_visible;

				self.focus(Some(id), by_keyboard);
				return;
			}

			stack.extend(self.tree.nodes[&id].children.iter().rev());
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
		self.settle_selection();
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
		// 画面に固定した要素の外側のように、スクロールしても見え方が変わらない祖先は動かさない。
		let holding: Vec<NodeId> = ancestors(&self.tree, id)
			.filter(|(_, holds)| *holds)
			.map(|(ancestor, _)| ancestor)
			.collect();

		for ancestor in holding {
			// `scroll` の通知を受けたアプリが、消していることがある。
			if self.tree.get(id).is_none() || self.tree.get(ancestor).is_none() {
				return;
			}

			let range = scroll_range(&self.tree, ancestor, &self.viewport);

			if range.size() == Point::default() {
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

	/// 選択のドラッグが端に近いとき、動かす要素を返す。押しただけで動かしていなければ `None`。
	fn next_auto_scroll(&self) -> Option<AutoScroll> {
		let press = self.input.presses.values().find(|press| {
			let moved = (press.last.x - press.start.x).hypot(press.last.y - press.start.y);

			press.selecting.is_some() && moved > TOUCH_SLOP
		})?;
		let (selecting, point) = (press.selecting?, position(&press.last));
		let from = match selecting {
			Selecting::Input(id) => id,
			Selecting::Text => self.tree.interaction.selection.as_ref()?.anchor_owner(),
		};
		// 画面に固定した要素の中からは、後ろの画面を動かさない。
		let holding = ancestors(&self.tree, from)
			.filter(|(_, holds)| *holds)
			.map(|(ancestor, _)| ancestor);

		std::iter::once(from).chain(holding).find_map(|target| {
			let speed = autoscroll::speed(self.visible_area(target), point);
			let (new, _) = self.scroll_step(target, speed);
			let moves = new != self.tree.nodes[&target].layout.scroll;

			moves.then_some(AutoScroll {
				target,
				speed,
				selecting,
				point,
			})
		})
	}

	/// 要素の枠のうち、画面とキーボードに隠れていない部分を返す。
	fn visible_area(&self, id: NodeId) -> Rect {
		let rect = screen_rect(&self.tree, id);
		let height = self.viewport.height - self.viewport.keyboard_height;
		let (left, top) = (rect.x.max(0.0), rect.y.max(0.0));
		let right = rect.right().min(self.viewport.width);
		let bottom = rect.bottom().min(height);

		Rect::new(left, top, (right - left).max(0.0), (bottom - top).max(0.0))
	}

	/// 選択のドラッグが端にある間、スクロールを進めて選択を広げる。
	pub(crate) fn auto_scroll(&mut self, now: Time) {
		let Some(last) = self.input.auto_scroll.take() else {
			return;
		};
		let Some(step) = self.next_auto_scroll() else {
			return;
		};
		let elapsed = (now - last).clamp(0.0, AUTO_SCROLL_STEP) as f32;
		let delta = Point {
			x: step.speed.x * elapsed,
			y: step.speed.y * elapsed,
		};

		self.input.auto_scroll = Some(now);
		let old = self.tree.nodes[&step.target].layout.scroll;
		let (new, _) = self.scroll_step(step.target, delta);

		if new == old {
			return;
		}

		self.scroll_node(
			step.target,
			Point {
				x: new.x - old.x,
				y: new.y - old.y,
			},
		);

		match step.selecting {
			// `scroll` の通知の中で、アプリがフォーカスを移すことがある。
			Selecting::Input(input) if self.focused_input() == Some(input) => {
				self.place_caret(input, step.point, true);
			}
			Selecting::Input(_) => {}
			Selecting::Text => self.extend_selection(step.point),
		}
	}

	/// キーボードと支援技術からのボタン操作には現在の表示領域の中心を渡す。
	pub(crate) fn press_button(&mut self, id: NodeId) {
		if self.tree.get(id).is_none_or(|node| !is_key_pressable(node))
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
			is_key_pressable(&self.tree.nodes[&id]) && !is_disabled(&self.tree, id)
		});

		if event.down && self.focus_named(event) {
			return true;
		}

		match &*event.key {
			"Tab" if event.down => self.move_focus(event.modifiers.shift),
			"ContextMenu" if event.down => self.open_menu_by_key(focus),
			"F10" if event.down && event.modifiers.shift => self.open_menu_by_key(focus),
			"Escape" if event.down && focus.is_some() => {
				self.focus(None, false);
				true
			}
			"Enter" if event.down && self.submit_input(event.repeat) => true,
			"Enter" | " " if is_button => {
				let id = focus.expect("確認済み");
				// DOMと同じく、Enterは押したとき、空白は離したときにクリックする。
				let clicks = (event.key == "Enter") == event.down && !event.repeat;

				if clicks {
					self.press_button(id);
				}

				true
			}
			"ArrowLeft" | "ArrowUp" | "ArrowRight" | "ArrowDown" | "Home" | "End"
				if event.down && self.move_in_group(&event.key) =>
			{
				true
			}
			_ => self.scroll_key(event),
		}
	}

	/// `nextFocusDown` などで指定した要素へフォーカスを移す。移せたかを返す。
	fn focus_named(&mut self, event: &KeyEvent) -> bool {
		let name = match &*event.key {
			"ArrowDown" => "nextFocusDown",
			"ArrowUp" => "nextFocusUp",
			"ArrowLeft" => "nextFocusLeft",
			"ArrowRight" => "nextFocusRight",
			"Tab" if !event.modifiers.shift => "nextFocusForward",
			_ => return false,
		};
		let focus = self.tree.interaction.focus;
		let target = focus
			.and_then(|id| self.tree.nodes[&id].element()?.text(name))
			.and_then(|name| self.tree.find_id(name))
			.filter(|id| is_focusable(&self.tree, *id) && input_available(&self.tree, *id));

		if let Some(target) = target {
			self.focus(Some(target), true);
			self.select_all_text(target);
		}

		target.is_some()
	}

	/// タブとラジオボタンは、WAI-ARIA と同じく矢印キーで隣を選ぶ。範囲は `tablist` か
	/// `radiogroup` の役割を持つ祖先で、なければ親の中。移せたかを返す。
	fn move_in_group(&mut self, key: &str) -> bool {
		let Some(focus) = self.tree.interaction.focus else {
			return false;
		};
		let role = |id: NodeId| self.tree.nodes[&id].element().and_then(role_of);
		let Some(kind @ (Role::Tab | Role::Radio)) = role(focus) else {
			return false;
		};
		let is_group = |id: &NodeId| {
			let element = self.tree.nodes[id].element();

			element.is_some_and(|e| matches!(e.text("role"), Some("tablist" | "radiogroup")))
		};
		let Some(group) = (self.tree.path(focus).skip(1).find(is_group))
			.or_else(|| self.tree.nodes[&focus].parent)
		else {
			return false;
		};
		let mut order = Vec::new();
		let mut stack = vec![group];

		while let Some(id) = stack.pop() {
			let node = &self.tree.nodes[&id];

			if node.style.layout.display == Display::None || node.is_disabled() {
				continue;
			}

			if role(id) == Some(kind) && !node.style.text.hidden {
				order.push(id);
			}

			stack.extend(node.children.iter().rev());
		}

		let Some(at) = order.iter().position(|id| *id == focus) else {
			return false;
		};
		let next = match key {
			"Home" => 0,
			"End" => order.len() - 1,
			"ArrowLeft" | "ArrowUp" => (at + order.len() - 1) % order.len(),
			_ => (at + 1) % order.len(),
		};
		let id = order[next];

		if id != focus {
			self.focus(Some(id), true);
			// フォーカスの通知中にアプリが画面を切り替えることがある。
			self.refresh_input_focus();

			if self.tree.interaction.focus == Some(id) {
				self.press_button(id);
			}
		}

		true
	}

	/// フォーカスした要素の中央で、メニューを開く操作を伝える。
	fn open_menu_by_key(&mut self, focus: Option<NodeId>) -> bool {
		let Some(target) = focus.or(self.tree.root) else {
			return false;
		};
		let rect = screen_rect(&self.tree, target);

		let center = Point {
			x: rect.x + rect.width / 2.0,
			y: rect.y + rect.height / 2.0,
		};

		self.open_menu(target, center) == Response::Prevented
	}

	/// 次か前の要素へフォーカスを移す。移せる要素があったかを返す。
	fn move_focus(&mut self, backward: bool) -> bool {
		let mut order = Vec::new();
		// 重ねた部品があれば、その中だけを回る。
		let start = crate::modal::top_modal(&self.tree).or(self.tree.root);
		let mut stack: Vec<NodeId> = start.into_iter().collect();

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
