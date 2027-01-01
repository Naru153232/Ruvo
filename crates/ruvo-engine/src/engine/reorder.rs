//! 並べ替えた行の遷移を、確定直前の見た目と再配置後の座標でつなぐ。

use ruvo_platform::{JsEngine, NodeId, Platform, TextSystem, Time};

use super::{Engine, Restyler};
use crate::css::style::TransformOp;
use crate::hit::screen_rect;

impl<P: Platform, J: JsEngine, T: TextSystem> Engine<P, J, T> {
	/// 親のスクロールと、隣の行がまだ移動中ならその時点の移動量も含める。
	pub(super) fn reorder_positions(&mut self) -> Vec<(NodeId, f32)> {
		let rows = std::mem::take(&mut self.tree.reordering);

		if self.viewport.reduced_motion || rows.is_empty() {
			return Vec::new();
		}

		let mut positions = Vec::with_capacity(rows.len());

		for id in rows {
			let Some(node) = self.tree.get(id).filter(|node| node.styled) else {
				continue;
			};
			let y = match node.style.paint.transform.as_slice() {
				[] => 0.0,
				[TransformOp::Translate(_, y, _)] => y.resolve(node.layout.rect.height),
				_ => continue,
			};

			positions.push((id, screen_rect(&self.tree, id).y + y));
		}

		positions
	}

	/// 配置だけで動いた分を引き、残った距離を各行の CSS の指定で動かす。
	pub(super) fn settle_rows(&mut self, positions: Vec<(NodeId, f32)>, now: Time) {
		for (id, y) in positions {
			if !self.tree.is_shown(id) {
				continue;
			}

			let offset = y - screen_rect(&self.tree, id).y;
			let node = self.tree.nodes.get_mut(&id).expect("表示中の行");

			if !node.motion.settle_y(&node.base, offset, now) {
				continue;
			}

			let (shown, continues) = node.motion.sample(&node.base, now);

			if continues {
				self.tree.moving.insert(id);
			} else {
				self.tree.moving.remove(&id);
			}

			Restyler {
				tree: &mut self.tree,
				styles: &self.styles,
				viewport: &self.viewport,
				now,
			}
			.show(id, shown);
		}
	}
}
