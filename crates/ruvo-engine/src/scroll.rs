//! スクロールの位置の計算。指、ホイール、トラックパッド、キーのどれで動かしても同じ規則を使う。
//!
//! - 内側の要素から順に動かし、余りを外側に渡す
//! - 指を離した後の慣性と、キーで動かすときの滑らかな移動
//! - 縦か横だけに動かす固定

mod bars;
mod options;
mod overscroll;

use ruvo_platform::{
	JsEngine, KeyEvent, NodeId, Platform, Point, TextSystem, Time, WheelEvent, WheelPhase,
};
use serde_json::json;

use crate::containing::scrollers;
use crate::css::style::Overflow;
use crate::engine::Engine;
use crate::hit::{ScrollRange, hit, scroll_range};

pub use bars::Bar;
pub(crate) use options::dismisses_keyboard;
use overscroll::Pull;

/// 指を離した後のスクロールが弱まる速さ。
const FLING_DECAY: f32 = 325.0;
/// これより遅くなったら止める速さ(1ミリ秒あたりのピクセル数)。
const FLING_STOP: f32 = 0.02;
/// 一方の動きがもう一方のこの倍数を超えたら、その向きだけに動かす。
const LOCK_RATIO: f32 = 1.7;
/// トラックパッドの向きを決めるまでの移動量。
const LOCK_TRAVEL: f32 = 4.0;
/// 矢印キーで動かす量。
const LINE: f32 = 40.0;
/// PageUp、PageDown、空白キーで動かす量。見えている長さに対する割合。
const PAGE: f32 = 0.9;
/// キーで動かすときに、残りの距離が縮まる速さ。
const GLIDE_DECAY: f32 = 60.0;
/// 目的の位置に着いたとみなす距離。
const GLIDE_STOP: f32 = 0.5;

/// 動いている途中のスクロール。
#[derive(Default)]
pub struct Scrolling {
	fling: Option<Fling>,
	glide: Option<Glide>,
	pull: Option<Pull>,
	pub(super) bars: Vec<Bar>,
	trackpad: Trackpad,
	/// 中身が縮んで位置を戻したが、まだアプリに伝えていない要素。
	clamped: Vec<NodeId>,
	/// `onContentSizeChange` のある要素と、最後に伝えた中身の大きさ。
	watched: Vec<(NodeId, Option<Point>)>,
}

/// 指を離した後に続くスクロール。
struct Fling {
	target: NodeId,
	velocity: Point,
	time: Time,
	/// 弱まる時間の定数。
	decay: f32,
}

/// キーで選んだ位置への移動。
struct Glide {
	target: NodeId,
	to: Point,
	time: Time,
}

/// トラックパッドに置いた指の状態。
#[derive(Default)]
struct Trackpad {
	stage: Stage,
	/// 指を置いてからの移動量。
	travel: Point,
	/// 最後に動いた時刻。
	time: Time,
	/// 最後に動かした要素。指を離し終えたときの吸着に使う。
	target: Option<NodeId>,
}

/// トラックパッドのスクロールの段階。
#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Stage {
	/// 段階の分からない装置か、操作をしていない。
	#[default]
	Idle,
	/// 指が触れている。
	Held,
	/// 指を離した後の、OS による慣性。
	Momentum,
	/// 端で跳ね返った後。残りの慣性では、もう跳ね返らない。
	Spent,
}

/// 指によるスクロール。
#[derive(Clone, Copy)]
pub struct Drag {
	/// 動かす一番内側の要素。余りは、その祖先に渡す。
	pub target: NodeId,
	pub axis: Axis,
}

/// 動かす向き。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Axis {
	Horizontal,
	Vertical,
	Both,
}

impl Axis {
	/// 移動量の大きいほうの向きを返す。
	fn dominant(delta: Point) -> Self {
		match delta.x.abs() > delta.y.abs() {
			true => Self::Horizontal,
			false => Self::Vertical,
		}
	}

	/// この向きの成分だけを残す。
	pub fn mask(self, delta: Point) -> Point {
		match self {
			Self::Horizontal => Point { y: 0.0, ..delta },
			Self::Vertical => Point { x: 0.0, ..delta },
			Self::Both => delta,
		}
	}
}

/// キー1回で動かす量の単位。
#[derive(Clone, Copy, PartialEq, Eq)]
enum Unit {
	Line,
	Page,
	End,
}

/// キーの表す単位と向きを返す。スクロールに使わないキーなら `None`。
fn key_motion(event: &KeyEvent) -> Option<(Unit, Point)> {
	let (unit, x, y) = match &*event.key {
		"ArrowLeft" => (Unit::Line, -1.0, 0.0),
		"ArrowRight" => (Unit::Line, 1.0, 0.0),
		"ArrowUp" => (Unit::Line, 0.0, -1.0),
		"ArrowDown" => (Unit::Line, 0.0, 1.0),
		"PageUp" => (Unit::Page, 0.0, -1.0),
		"PageDown" => (Unit::Page, 0.0, 1.0),
		" " if event.modifiers.shift => (Unit::Page, 0.0, -1.0),
		" " => (Unit::Page, 0.0, 1.0),
		"Home" => (Unit::End, 0.0, -1.0),
		"End" => (Unit::End, 0.0, 1.0),
		_ => return None,
	};

	Some((unit, Point { x, y }))
}

/// 2つの点の、同じ成分どうしを計算する。
fn zip(a: Point, b: Point, f: impl Fn(f32, f32) -> f32) -> Point {
	Point {
		x: f(a.x, b.x),
		y: f(a.y, b.y),
	}
}

/// 原点からの距離を返す。
fn length(point: Point) -> f32 {
	point.x.hypot(point.y)
}

impl Scrolling {
	/// 続けて描く必要があるかを返す。
	pub fn is_moving(&self) -> bool {
		self.fling.is_some()
			|| self.glide.is_some()
			|| self.pull.as_ref().is_some_and(Pull::is_returning)
			|| self.bars.iter().any(Bar::is_fading)
			|| !self.clamped.is_empty()
	}

	/// 次に処理が必要な時刻を返す。
	pub fn next_wake(&self) -> Option<Time> {
		self.bars.iter().filter_map(Bar::fade_time).reduce(f64::min)
	}
}

impl<P: Platform, J: JsEngine, T: TextSystem> Engine<P, J, T> {
	/// 慣性とキーによる移動を止める。端より先に引いていれば、戻し始める。
	pub(crate) fn stop_scroll(&mut self) {
		self.input.scrolling.glide = None;

		if let Some(fling) = self.input.scrolling.fling.take() {
			self.release_pull(Point::default());
			self.emit_position(fling.target, "momentumscrollend");
		}
	}

	/// 今のスクロール位置を添えて、アプリに伝える。
	pub(crate) fn emit_position(&mut self, id: NodeId, kind: &str) {
		let Some(node) = self.tree.get(id) else {
			return;
		};
		let scroll = node.layout.scroll;

		self.emit(id, kind, json!({ "left": scroll.x, "top": scroll.y }));
	}

	/// 中身の大きさを知らせる要素を登録するか、外す。
	pub(crate) fn watch_content(&mut self, id: NodeId, watch: bool) {
		let watched = &mut self.input.scrolling.watched;

		watched.retain(|(target, _)| *target != id);

		if watch {
			watched.push((id, None));
		}
	}

	/// 中身の大きさが変わった要素を、アプリに伝える。
	pub(crate) fn report_content_sizes(&mut self) {
		if self.input.scrolling.watched.is_empty() {
			return;
		}

		let mut watched = std::mem::take(&mut self.input.scrolling.watched);
		let mut changed = Vec::new();

		watched.retain_mut(|(id, last)| {
			let Some(node) = self.tree.get(*id) else {
				return false;
			};
			let range = scroll_range(&self.tree, *id, &self.viewport).size();
			// 収まっている向きは、枠ではなく中身の大きさを伝える。
			let (flow, [top, right, bottom, left]) = (node.layout.flow, node.layout.padding);
			let along = |range: f32, view: f32, content: f32| match range > 0.0 {
				true => view + range,
				false => content,
			};
			let size = Point {
				x: along(
					range.x,
					node.layout.rect.width,
					flow.right - flow.left + left + right,
				),
				y: along(
					range.y,
					node.layout.rect.height,
					flow.bottom - flow.top + top + bottom,
				),
			};

			if *last != Some(size) {
				*last = Some(size);
				changed.push((*id, size));
			}

			true
		});
		self.input.scrolling.watched = watched;

		for (id, size) in changed {
			self.emit(
				id,
				"contentsizechange",
				json!({ "width": size.x, "height": size.y }),
			);
		}
	}

	/// 指を離したときの吸着先を返す。指定がなければ `None`。
	fn snap_to(&self, id: NodeId, velocity: Point) -> Option<Point> {
		let node = self.tree.get(id)?;
		let range = self.user_range(id);
		let size = range.size();
		// 縦横の両方に動く枠では、払った向きに合わせる。止めて離したら、枠の並びの向き。
		let sideways = match velocity == Point::default() {
			true => node
				.element()
				.is_some_and(|element| element.classes.iter().any(|c| &**c == "ruvo-horizontal")),
			false => velocity.x.abs() > velocity.y.abs(),
		};
		let horizontal = size.x > 0.0 && (sideways || size.y <= 0.0);
		let pick = |point: Point| options::component(point, horizontal);
		let now = node.layout.scroll;
		let decay = options::decay(&self.tree, id, FLING_DECAY);
		let axis = options::Axis {
			now: pick(now),
			// ほとんど止まっている指は、勢いを付けない。
			end: match pick(velocity).abs() > FLING_STOP {
				true => pick(now) + pick(velocity) * decay,
				false => pick(now),
			},
			min: pick(range.min),
			max: pick(range.max),
			view: match horizontal {
				true => node.layout.rect.width,
				false => node.layout.rect.height,
			},
		};
		let to = options::target(&self.tree, id, &axis)?;

		Some(match horizontal {
			true => Point { x: to, ..now },
			false => Point { y: to, ..now },
		})
	}

	/// 吸着先があれば、そこへの移動を始める。始めたら `true`。
	fn start_snap(&mut self, target: NodeId, velocity: Point) -> bool {
		// ホストは指の下の子を渡すことがあるので、実際に動く祖先を選ぶ。
		let Some(id) = scrollers(&self.tree, target)
			.find(|id| self.user_range(*id).size() != Point::default())
		else {
			return false;
		};
		let Some(to) = self.snap_to(id, velocity) else {
			return false;
		};

		self.glide_to(id, to);
		true
	}

	/// `to` までの移動を始める。動きを減らす設定では、すぐに移る。
	pub(crate) fn glide_to(&mut self, id: NodeId, to: Point) {
		let Some(node) = self.tree.get(id) else {
			return;
		};
		let now = node.layout.scroll;

		if self.viewport.reduced_motion {
			self.scroll_node(id, zip(to, now, |to, now| to - now));
			return;
		}

		self.input.scrolling.glide = Some(Glide {
			target: id,
			to,
			time: self.platform.now(),
		});
		self.dirty = true;
	}

	/// 慣性で動いている要素と、端から戻っている途中の要素を返す。
	pub(crate) fn moving_scrollers(&self) -> [Option<NodeId>; 2] {
		let scrolling = &self.input.scrolling;
		let flung = scrolling.fling.as_ref().and_then(|fling| {
			self.tree.get(fling.target)?;

			// 内側が端に着いていれば、動いているのは余りを受け取る外側になる。
			scrollers(&self.tree, fling.target).find(|id| {
				let (new, _) = self.scroll_step(*id, fling.velocity);

				new != self.tree.nodes[id].layout.scroll
			})
		});
		let returning = (scrolling.pull.as_ref())
			.filter(|pull| pull.is_returning())
			.map(Pull::target);

		[flung, returning]
	}

	/// 時刻に合わせてスクロールを進める。
	pub(crate) fn advance_scroll(&mut self, now: Time) {
		self.fling(now);
		self.glide(now);
		self.return_pull(now);
		self.fade_bars(now);
	}

	/// 指の移動でスクロールする。端まで動いたら、対応する環境ではその先へ引く。
	pub(crate) fn drag_scroll(&mut self, target: NodeId, delta: Point) {
		let left = self.relax_pull(target, delta);
		let rest = self.scroll(target, left);

		self.pull(target, rest);
	}

	/// 指を離した後の動きを始める。
	pub(crate) fn throw_scroll(&mut self, target: NodeId, velocity: Point) {
		let by = self
			.input
			.scrolling
			.pull
			.as_ref()
			.map_or(Point::default(), Pull::by);
		let outward = by.x * velocity.x + by.y * velocity.y >= 0.0;

		// 端より先に引いたまま離したら、内側へ払ったときだけ慣性を続ける。
		if by != Point::default() && outward {
			self.release_pull(velocity);
			return;
		}

		if by == Point::default() && self.start_snap(target, velocity) {
			return;
		}

		if length(velocity) <= FLING_STOP {
			self.release_pull(Point::default());
			return;
		}

		self.input.scrolling.fling = Some(Fling {
			target,
			velocity,
			time: self.platform.now(),
			decay: options::decay(&self.tree, target, FLING_DECAY),
		});
		self.emit_position(target, "momentumscrollbegin");
	}

	/// ドラッグで動かす要素と向きを返す。動かせるものがなければ `None`。
	///
	/// 押した要素ではなく、スクロールする要素を返す。長い一覧では、動かしている間に押した行が消える。
	pub(crate) fn scroll_start(&self, target: NodeId, travel: Point) -> Option<Drag> {
		let axis = self.locked_axis(target, travel);

		if !self.can_scroll(target, axis.mask(travel)) {
			return None;
		}

		let is_scrollable = |id: &NodeId| self.pull_range(*id) != Point::default();
		let target = scrollers(&self.tree, target).find(is_scrollable)?;

		Some(Drag { target, axis })
	}

	/// 固定する向きを返す。縦横に動く要素を斜めに動かしたときだけ固定しない。
	fn locked_axis(&self, target: NodeId, travel: Point) -> Axis {
		let (x, y) = (travel.x.abs(), travel.y.abs());
		let diagonal = x < y * LOCK_RATIO && y < x * LOCK_RATIO;
		let mut ranges = scrollers(&self.tree, target).map(|id| self.user_range(id).size());
		let inner = ranges.find(|range| *range != Point::default());

		match inner {
			Some(range) if diagonal && range.x > 0.0 && range.y > 0.0 => Axis::Both,
			_ => Axis::dominant(travel),
		}
	}

	/// この向きに動かせる祖先があるかを返す。端より先へ引ける場合も含む。
	fn can_scroll(&self, target: NodeId, delta: Point) -> bool {
		let moves = scrollers(&self.tree, target).any(|id| {
			let (new, _) = self.scroll_step(id, delta);

			new != self.tree.nodes[&id].layout.scroll
		});

		moves || self.pull_target(target, delta).is_some()
	}

	/// 操作で動かせる範囲を返す。`overflow: hidden` の要素は操作では動かない。
	fn user_range(&self, id: NodeId) -> ScrollRange {
		let mut range = scroll_range(&self.tree, id, &self.viewport);
		let style = &self.tree.nodes[&id].style.layout;

		if !options::enabled(&self.tree, id) {
			return ScrollRange {
				min: Point::default(),
				max: Point::default(),
			};
		}

		if style.overflow_x != Overflow::Scroll {
			(range.min.x, range.max.x) = (0.0, 0.0);
		}

		if style.overflow_y != Overflow::Scroll {
			(range.min.y, range.max.y) = (0.0, 0.0);
		}

		range
	}

	/// スクロールした後の位置と、使わなかった移動量を返す。
	pub(crate) fn scroll_step(&self, id: NodeId, delta: Point) -> (Point, Point) {
		let ScrollRange { min, max } = self.user_range(id);
		let now = self.tree.nodes[&id].layout.scroll;
		let step = |now: f32, delta: f32, min: f32, max: f32| {
			if max <= min {
				return (now, delta);
			}

			let wanted = now + delta;
			let new = wanted.clamp(min, max);

			// 端に着いていなければ、足し算の丸めの誤差を余りにしない。
			match new == wanted {
				true => (new, 0.0),
				false => (new, wanted - new),
			}
		};
		let x = step(now.x, delta.x, min.x, max.x);
		let y = step(now.y, delta.y, min.y, max.y);

		(Point { x: x.0, y: y.0 }, Point { x: x.1, y: y.1 })
	}

	/// 内側の要素から順にスクロールし、余りを外側に渡す。最後まで使わなかった量を返す。
	fn scroll(&mut self, target: NodeId, mut delta: Point) -> Point {
		for id in scrollers(&self.tree, target).collect::<Vec<_>>() {
			// `scroll` の通知を受けたアプリが、この祖先を消すことがある。
			let Some(node) = self.tree.get(id) else {
				break;
			};
			let old = node.layout.scroll;
			let (new, rest) = self.scroll_step(id, delta);

			delta = rest;

			if new != old {
				self.set_scroll(id, new);
			}
		}

		delta
	}

	/// 1つの要素だけを、範囲の中でスクロールする。
	pub(crate) fn scroll_node(&mut self, id: NodeId, by: Point) {
		let range = scroll_range(&self.tree, id, &self.viewport);
		let old = self.tree.nodes[&id].layout.scroll;
		let new = range.clamp(zip(old, by, |old, by| old + by));

		if new != old {
			self.set_scroll(id, new);
		}
	}

	/// スクロールの位置を変え、アプリに伝える。
	fn set_scroll(&mut self, id: NodeId, scroll: Point) {
		if let Some(node) = self.tree.get_mut(id) {
			node.layout.scroll = scroll;
			self.dirty = true;
			self.show_bar(id);
			self.emit(id, "scroll", json!({ "left": scroll.x, "top": scroll.y }));
		}
	}

	/// 中身が縮んだときに、行き過ぎたスクロールを戻す。
	pub(crate) fn clamp_scroll(&mut self) {
		let scrolled = self
			.tree
			.nodes
			.iter()
			.filter(|(_, node)| node.layout.scroll != Point::default());

		for id in scrolled.map(|(id, _)| *id).collect::<Vec<_>>() {
			let range = scroll_range(&self.tree, id, &self.viewport);
			let node = self.tree.nodes.get_mut(&id).expect("確認済み");
			let new = range.clamp(node.layout.scroll);

			if new != node.layout.scroll {
				node.layout.scroll = new;

				// 入力欄の中の位置は、編集に合わせてEngineが決めるので伝えない。
				if !node.is_text_field() {
					self.input.scrolling.clamped.push(id);
				}
			}
		}
	}

	/// 中身が縮んで戻した位置を、アプリに伝える。配置の途中で画面が変わらないよう、後で呼ぶ。
	pub(crate) fn report_clamped(&mut self) {
		for id in std::mem::take(&mut self.input.scrolling.clamped) {
			if let Some(node) = self.tree.get(id) {
				self.set_scroll(id, node.layout.scroll);
			}
		}
	}

	/// 指を離した後のスクロールを進める。
	fn fling(&mut self, now: Time) {
		let Some(mut fling) = self.input.scrolling.fling.take() else {
			return;
		};

		if self.tree.get(fling.target).is_none() {
			self.release_pull(Point::default());
			return;
		}

		let elapsed = (now - fling.time) as f32;
		let decay = (-elapsed / fling.decay).exp();
		let distance = fling.decay * (1.0 - decay);
		let delta = Point {
			x: fling.velocity.x * distance,
			y: fling.velocity.y * distance,
		};
		let left = self.relax_pull(fling.target, delta);
		let rest = self.scroll(fling.target, left);
		let moved = left != delta || rest != left;

		// 端に着いた向きは、残りの勢いで跳ね返る。
		if self.launch_pull(fling.target, rest, fling.velocity) {
			fling.velocity = zip(fling.velocity, rest, |velocity, rest| match rest == 0.0 {
				true => velocity,
				false => 0.0,
			});
		}

		fling.velocity.x *= decay;
		fling.velocity.y *= decay;
		fling.time = now;

		// 時間が進んでいなければ、動かなくても続ける。
		if length(fling.velocity) > FLING_STOP && (moved || elapsed <= 0.0) {
			self.input.scrolling.fling = Some(fling);
		} else {
			self.release_pull(Point::default());
			self.emit_position(fling.target, "momentumscrollend");
		}
	}

	/// キーで選んだ位置へ近づける。
	fn glide(&mut self, now: Time) {
		let Some(mut glide) = self.input.scrolling.glide.take() else {
			return;
		};
		let Some(node) = self.tree.get(glide.target) else {
			return;
		};
		let elapsed = (now - glide.time) as f32;
		let old = node.layout.scroll;
		let left = zip(glide.to, old, |to, old| to - old);

		if length(left) < GLIDE_STOP {
			self.scroll_node(glide.target, left);
			return;
		}

		let part = 1.0 - (-elapsed / GLIDE_DECAY).exp();

		self.scroll_node(
			glide.target,
			Point {
				x: left.x * part,
				y: left.y * part,
			},
		);
		let node = self.tree.get(glide.target);
		let moved = node.is_some_and(|node| node.layout.scroll != old);

		// 中身が縮んで目的の位置へ進めなくなったら終える。
		if moved || elapsed <= 0.0 {
			glide.time = now;
			self.input.scrolling.glide = Some(glide);
		}
	}

	/// ホイールを処理し、何かがスクロールしたかを返す。
	pub(crate) fn wheel(&mut self, event: WheelEvent) -> bool {
		self.stop_scroll();
		let now = self.platform.now();
		let point = Point {
			x: event.x,
			y: event.y,
		};
		let delta = Point {
			x: event.delta_x,
			y: event.delta_y,
		};
		let Some(target) = hit(&self.tree, point) else {
			return false;
		};
		let elapsed = (now - self.input.scrolling.trackpad.time).max(1.0) as f32;
		let stage = self.input.scrolling.trackpad.stage;

		self.input.scrolling.trackpad.time = now;

		if stage == Stage::Idle {
			return self.scroll(target, delta) != delta;
		}

		self.input.scrolling.trackpad.target = scrollers(&self.tree, target)
			.find(|id| self.user_range(*id).size() != Point::default());

		let delta = self.lock_trackpad(target, delta);
		let left = match stage {
			Stage::Held => self.relax_pull(target, delta),
			_ => delta,
		};
		let rest = self.scroll(target, left);
		let moved = left != delta || rest != left;
		let velocity = Point {
			x: delta.x / elapsed,
			y: delta.y / elapsed,
		};

		match stage {
			Stage::Held => self.pull(target, rest) || moved,
			Stage::Momentum if self.launch_pull(target, rest, velocity) => {
				self.input.scrolling.trackpad.stage = Stage::Spent;
				true
			}
			_ => moved,
		}
	}

	/// トラックパッドの動きを、縦か横に固定する。
	fn lock_trackpad(&mut self, target: NodeId, delta: Point) -> Point {
		let trackpad = &mut self.input.scrolling.trackpad;

		// 慣性に移った後は、指で動かしていたときの向きを保つ。
		if trackpad.stage == Stage::Held && length(trackpad.travel) < LOCK_TRAVEL {
			trackpad.travel = zip(trackpad.travel, delta, |travel, delta| travel + delta);
		}

		let travel = trackpad.travel;

		self.locked_axis(target, travel).mask(delta)
	}

	/// トラックパッドに指を置いたか、離したかを反映する。
	pub(crate) fn wheel_phase(&mut self, phase: WheelPhase) {
		match phase {
			WheelPhase::Began => {
				self.stop_scroll();
				self.input.scrolling.trackpad = Trackpad {
					stage: Stage::Held,
					travel: Point::default(),
					time: self.platform.now(),
					target: None,
				};
			}
			WheelPhase::Released => {
				let pulled = self.input.scrolling.pull.is_some();

				// 引いたまま離したら戻すだけにし、続く慣性では跳ね返らない。
				self.input.scrolling.trackpad.stage = match pulled {
					true => Stage::Spent,
					false => Stage::Momentum,
				};
				self.release_pull(Point::default());
			}
			WheelPhase::Ended => {
				let trackpad = std::mem::take(&mut self.input.scrolling.trackpad);
				let pulled = self.input.scrolling.pull.is_some();

				self.release_pull(Point::default());

				if let Some(target) = trackpad.target.filter(|_| !pulled) {
					self.start_snap(target, Point::default());
				}
			}
		}
	}

	/// トラックパッドから指を離した後の慣性を始める。速さは1ミリ秒あたりのピクセル数で渡す。
	///
	/// OS が慣性の移動量を送らないホストが、`WheelPhase::Released` の代わりに呼ぶ。
	pub fn throw_wheel(&mut self, point: Point, velocity: Point) {
		let trackpad = std::mem::take(&mut self.input.scrolling.trackpad);

		match hit(&self.tree, point) {
			Some(target) => {
				let axis = self.locked_axis(target, trackpad.travel);

				self.throw_scroll(target, axis.mask(velocity));
			}
			None => self.release_pull(Point::default()),
		}

		self.settle();
	}

	/// 矢印、PageUp、PageDown、空白、Home、End でスクロールする。使ったかを返す。
	pub(crate) fn scroll_key(&mut self, event: &KeyEvent) -> bool {
		let modifiers = event.modifiers;

		// 入力欄にフォーカスがある間は、欄がこれらのキーを使う。
		if !event.down || modifiers.shortcut() || modifiers.alt || self.focused_input().is_some() {
			return false;
		}

		let Some((unit, direction)) = key_motion(event) else {
			return false;
		};
		let center = Point {
			x: self.viewport.width / 2.0,
			y: self.viewport.height / 2.0,
		};
		let starts = [
			self.tree.interaction.focus,
			self.input.mouse.and_then(|point| hit(&self.tree, point)),
			hit(&self.tree, center),
		];
		// 横にだけ動く要素では、ページ単位のキーで横に動かす。
		let sideways = Point {
			x: direction.y,
			y: direction.x,
		};
		let directions = match unit {
			Unit::Line => vec![direction],
			_ => vec![direction, sideways],
		};

		for start in starts.into_iter().flatten() {
			for direction in &directions {
				if let Some(id) = self.key_target(start, *direction) {
					self.start_glide(id, unit, *direction);
					return true;
				}
			}
		}

		false
	}

	/// キーで動かす要素を返す。端に着いた要素しかなければ、その一番内側を返す。
	fn key_target(&self, start: NodeId, direction: Point) -> Option<NodeId> {
		let is_scrollable = |id: &NodeId| {
			let range = self.user_range(*id).size();

			range.x * direction.x.abs() + range.y * direction.y.abs() > 0.0
		};
		let path: Vec<NodeId> = scrollers(&self.tree, start).filter(is_scrollable).collect();
		let moves = |id: &&NodeId| {
			let (new, _) = self.scroll_step(**id, direction);

			new != self.tree.nodes[*id].layout.scroll
		};

		path.iter().find(moves).or(path.first()).copied()
	}

	/// キーが示す位置への移動を始める。続けて押したら、向かっている位置からさらに進める。
	fn start_glide(&mut self, id: NodeId, unit: Unit, direction: Point) {
		let range = self.user_range(id);
		let layout = &self.tree.nodes[&id].layout;
		let (now, size) = (layout.scroll, layout.rect);
		let from = match &self.input.scrolling.glide {
			Some(glide) if glide.target == id => glide.to,
			_ => now,
		};
		let amount = match unit {
			Unit::Line => Point { x: LINE, y: LINE },
			Unit::Page => Point {
				x: size.width * PAGE,
				y: size.height * PAGE,
			},
			Unit::End => range.size(),
		};
		let by = zip(direction, amount, |direction, amount| direction * amount);
		let to = range.clamp(zip(from, by, |from, by| from + by));

		self.stop_scroll();
		self.glide_to(id, to);
	}
}
