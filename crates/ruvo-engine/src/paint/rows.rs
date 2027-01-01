//! 上から順に並ぶ単純な行を、配置済みの座標で二分探索する。
//!
//! 全行をツリーに残したまま、別の段がなく、絵と操作が届く上下の限界を求められる一覧にだけ使う。
//! 行ごとの情報は複製せず、一覧ごとに上端からの距離を2つ持つ。

use ruvo_platform::{NodeId, Point, Rect};

use super::stacking::forms_layer;
use super::visible::{run_bounds, spill};
use crate::css::style::{Display, PaintStyle};
use crate::tree::{Node, Tree};

/// 短い並びでは、通常の調べ方だけを使う。
const MIN_ROWS: usize = 64;

/// 全行の描画と操作が収まる、各行の上端を基準にした範囲。
pub(crate) struct Rows {
	top: f32,
	bottom: f32,
}

/// 描画なら親の原点と切り抜き、当たり判定なら親の中身の座標での縦位置。
pub(crate) enum Window {
	Paint(f32, Option<Rect>),
	Hit(f32),
}

impl Tree {
	/// 配置後のスクロール枠で、通常の並びだけを調べればよいか確かめる。
	pub(crate) fn index_rows(&mut self, id: NodeId) {
		let children = &self.nodes[&id].children;

		if children.len() >= MIN_ROWS
			&& !self.rows.contains_key(&id)
			&& let Some(rows) = Rows::inspect(self, children)
		{
			self.rows.insert(id, rows);
		}
	}

	/// ホバーで色だけ変わった行は同じ範囲を使える。重ね方や影が変わる行は通常の探索に戻す。
	/// 段落の形や文字の影、行の位置が変わる場合は、再配置で全体を調べ直す。
	pub(crate) fn check_row(&mut self, id: NodeId, old: Option<&PaintStyle>) {
		if self.rows.is_empty() {
			return;
		}

		let node = &self.nodes[&id];

		if let Some(parent) = node.parent.filter(|id| self.rows.contains_key(id))
			&& (!simple(self, id, node)
				|| old.is_some_and(|old| spill(old) != spill(&node.style.paint)))
		{
			self.rows.remove(&parent);
		}
	}

	/// 行の挿入や削除の後、配置が終わるまでは古い座標を使わない。
	pub(crate) fn simple_rows(&self, id: NodeId) -> Option<&Rows> {
		if self.needs_layout {
			return None;
		}

		self.rows.get(&id)
	}
}

impl Rows {
	/// 上端が単調に並び、文字列以外の子を持たないことを確かめ、文字や影のはみ出しも含める。
	fn inspect(tree: &Tree, children: &[NodeId]) -> Option<Self> {
		let mut last = f32::NEG_INFINITY;
		let mut top = 0.0_f32;
		let mut bottom = 0.0_f32;

		for &id in children {
			let node = &tree.nodes[&id];
			let rect = node.layout.rect;

			if !rect.y.is_finite() || rect.y < last || !simple(tree, id, node) {
				return None;
			}

			last = rect.y;
			let by = spill(&node.style.paint);

			top = top.min(-by);
			bottom = bottom.max(-by + (rect.height + 2.0 * by)).max(rect.height);

			for run in &node.layout.runs {
				let bounds = run_bounds(tree, run);

				top = top.min(bounds.y).min(run.rect.y);
				bottom = bottom.max(bounds.bottom()).max(run.rect.bottom());
			}
		}

		Some(Self { top, bottom })
	}

	/// 通常の判定と同じ順で座標を足し引きする。境界ちょうどの行は残し、通常の判定に任せる。
	pub(super) fn candidates<'a>(
		&self,
		tree: &Tree,
		ids: &'a [NodeId],
		window: Window,
	) -> &'a [NodeId] {
		let y = |id: &NodeId| tree.nodes[id].layout.rect.y;
		let (first, end) = match window {
			Window::Paint(_, None) => return ids,
			Window::Paint(origin, Some(clip)) => (
				ids.partition_point(|id| origin + y(id) + self.bottom < clip.y),
				ids.partition_point(|id| origin + y(id) + self.top <= clip.bottom()),
			),
			Window::Hit(at) => (
				ids.partition_point(|id| at - y(id) > self.bottom),
				ids.partition_point(|id| at - y(id) >= self.top),
			),
		};

		&ids[first.min(end)..end]
	}
}

/// 重ね方や位置、操作範囲が独立して変わる要素は、これまでどおり1つずつ調べる。
fn simple(tree: &Tree, id: NodeId, node: &Node) -> bool {
	let (style, layout) = (&node.style, &node.layout);

	matches!(node.tag(), "view" | "text")
		&& !matches!(style.layout.display, Display::None | Display::Contents)
		&& !style.layout.scrolls()
		&& style.layout.order == 0
		&& !style.paint.hides_back
		&& !forms_layer(tree, node)
		&& node.touch().is_none()
		&& !tree.surfaces.contains(&id)
		&& layout.stuck.is_none()
		&& layout.offset() == Point::default()
		&& layout.stretch == Point::default()
		&& node
			.children
			.iter()
			.all(|id| tree.nodes[id].element().is_none())
}

#[cfg(test)]
mod tests;
