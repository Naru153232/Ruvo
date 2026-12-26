//! `ref` からの要素への操作。新しい内容の配置が決まってから行う。

use ruvo_platform::{JsEngine, NodeId, Platform, Point, TextSystem};
use serde_json::json;

use crate::engine::Engine;
use crate::hit::screen_rect;
use crate::input::focus_target;

/// 一度の配置では届かない大きさ。範囲の端に丸められる。
const END: f32 = 1.0e9;

/// 要素への操作。
pub(crate) enum Command {
	Focus,
	Blur,
	/// 省いた方向は変えない。
	ScrollTo(Option<f32>, Option<f32>),
	ScrollToEnd,
	/// 位置と大きさを、番号を付けて返す。
	Measure(u64),
}

impl<P: Platform, J: JsEngine, T: TextSystem> Engine<P, J, T> {
	/// ためた操作を順に行う。消えた要素への操作は捨てる。
	pub(crate) fn run_commands(&mut self) {
		for (id, command) in std::mem::take(&mut self.commands) {
			if self.tree.get(id).is_some() {
				self.run_command(id, command);
			}
		}
	}

	/// 操作を1つ行う。
	fn run_command(&mut self, id: NodeId, command: Command) {
		match command {
			Command::Focus => {
				// 重ねた部品の後ろには、フォーカスを移さない。
				let inside = crate::modal::top_modal(&self.tree)
					.is_none_or(|modal| self.tree.path(id).any(|node| node == modal));

				if inside && focus_target(&self.tree, id) == Some(id) {
					self.focus(Some(id), true);
				}
			}
			Command::Blur => {
				if self.tree.interaction.focus == Some(id) {
					self.focus(None, false);
				}
			}
			Command::ScrollTo(x, y) => {
				let now = self.tree.nodes[&id].layout.scroll;
				let by = Point {
					x: x.map_or(0.0, |x| x - now.x),
					y: y.map_or(0.0, |y| y - now.y),
				};

				self.stop_scroll();
				self.scroll_node(id, by);
			}
			Command::Measure(token) => {
				let own = self.tree.nodes[&id].layout.rect;
				let page = screen_rect(&self.tree, id);
				let payload = json!({
					"token": token,
					"x": own.x,
					"y": own.y,
					"width": own.width,
					"height": own.height,
					"pageX": page.x,
					"pageY": page.y,
				});

				self.emit(id, "measured", payload);
			}
			Command::ScrollToEnd => {
				self.stop_scroll();
				self.scroll_node(id, Point { x: END, y: END });
			}
		}
	}
}
