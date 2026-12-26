//! ポインターを離したときの操作と取り消し。

use super::{focus_target, input_available, point_payload, pointer_payload};
use crate::engine::Engine;
use crate::hit::{hit, local_point};
use crate::tree::Node;
use ruvo_platform::{JsEngine, NodeId, Platform, Point, PointerEvent, PointerKind, TextSystem};

impl<P: Platform, J: JsEngine, T: TextSystem> Engine<P, J, T> {
	/// 離したときの処理をする。
	pub(super) fn pointer_up(&mut self, event: PointerEvent, point: Point) -> bool {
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
	pub(super) fn pointer_cancel(&mut self, event: PointerEvent) -> bool {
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
}
