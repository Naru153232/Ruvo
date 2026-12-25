//! `position: absolute` と `fixed` の要素の配置。

use velix_platform::{NodeId, Point, Rect, Viewport};

use super::flex::limit;
use super::{Edges, Item, Layouter, outer_size, ratio_width};
use crate::css::style::{Align, Direction, Justify, LayoutStyle, Position};
use crate::paint::stacking::is_fixed_to_screen;

/// 位置と大きさの基準。
#[derive(Clone, Copy)]
enum Basis {
	/// 画面。
	Screen,
	/// 変形や `filter` のある、最も近い祖先。
	Holder,
	/// 位置を指定した最も近い祖先。`Holder` になる祖先も含む。
	Positioned,
}

impl Layouter<'_> {
	/// 並びから外れた要素を、外側のものから順に置く。
	pub(super) fn place_out_of_flow(&mut self, viewport: &Viewport) {
		let root = self.tree.root;
		let mut list: Vec<(usize, NodeId)> = (self.tree.out_of_flow.iter())
			.filter_map(|id| {
				let mut depth = 0;
				let last = self.tree.path(*id).inspect(|_| depth += 1).last();

				(last == root && Some(*id) != root).then_some((depth, *id))
			})
			.collect();

		list.sort_unstable();

		for (_, id) in list {
			self.place_absolute(id, viewport);
		}
	}

	/// 基準になる四角形を、`parent` の枠の左上を原点として返す。最後の値は基準の要素。
	fn containing_block(
		&self,
		parent: NodeId,
		basis: Basis,
		viewport: &Viewport,
	) -> (Rect, Option<NodeId>) {
		let mut offset = Point::default();

		for id in self.tree.path(parent) {
			let node = &self.tree.nodes[&id];
			let rect = node.layout.rect;
			let style = &node.style;
			let holds = style.paint.holds_fixed();
			let positioned = style.layout.position != Position::Static || node.parent.is_none();
			let is_basis = match basis {
				Basis::Screen => false,
				Basis::Holder => holds,
				Basis::Positioned => holds || positioned,
			};

			if is_basis {
				let whole = Rect::new(offset.x, offset.y, rect.width, rect.height);

				return (whole.inset(style.layout.border_insets()), Some(id));
			}

			offset.x -= rect.x;
			offset.y -= rect.y;
		}

		let rect = Rect::new(offset.x, offset.y, viewport.width, viewport.height);

		(rect, None)
	}

	/// 1つの要素を置く。
	fn place_absolute(&mut self, id: NodeId, viewport: &Viewport) {
		let style = self.style(id);
		let style = &style.layout;
		let Some(parent) = self.tree.nodes[&id].parent else {
			return;
		};

		if self
			.tree
			.path(id)
			.any(|id| self.tree.nodes[&id].style.layout.display == crate::css::style::Display::None)
		{
			return;
		}

		let basis = match style.position == Position::Fixed {
			true if is_fixed_to_screen(self.tree, id) => Basis::Screen,
			true => Basis::Holder,
			false => Basis::Positioned,
		};
		let (block, owner) = self.containing_block(parent, basis, viewport);
		let edges = Edges::new(style, block.width);
		let inset = [
			style.inset[0].map(|length| length.resolve(block.height)),
			style.inset[1].map(|length| length.resolve(block.width)),
			style.inset[2].map(|length| length.resolve(block.height)),
			style.inset[3].map(|length| length.resolve(block.width)),
		];
		let margin = |side: usize| style.margin[side].map_or(0.0, |m| m.resolve(block.width));
		let room_x =
			block.width - inset[1].unwrap_or(0.0) - inset[3].unwrap_or(0.0) - margin(1) - margin(3);
		let size_x = |length| outer_size(length, Some(block.width), style.border_box, edges.x());
		let size_y = |length| outer_size(length, Some(block.height), style.border_box, edges.y());
		let ratio = self.aspect_ratio(id, &self.style(id));
		// 比率があるときは、幅が決まらない場合だけ、上下の指定で高さを決める。
		let stretches_x = inset[1].is_some() && inset[3].is_some();
		let follows_height = style.width.is_none() && !stretches_x && !self.is_image(id);
		let height = size_y(style.height).or_else(|| {
			let room = block.height - inset[0]? - inset[2]? - margin(0) - margin(2);

			(ratio.is_none() || follows_height).then_some(room.max(0.0))
		});
		// 中身と幅の基準にもなるので、先に最小と最大に収める。
		let limits = (size_y(style.min_height), size_y(style.max_height));
		let height = height.map(|height| limit(height, limits));
		let width = size_x(style.width)
			.or_else(|| Some(ratio_width(style, ratio?, height?, [edges.x(), edges.y()])))
			.or_else(|| stretches_x.then_some(room_x.max(0.0)))
			.unwrap_or_else(|| self.fit_width(parent, Item::Node(id), room_x.max(0.0), height))
			.min(size_x(style.max_width).unwrap_or(f32::INFINITY))
			.max(size_x(style.min_width).unwrap_or(0.0));
		let constraint = self.constraint(
			style,
			width,
			height,
			[Some(block.width), Some(block.height)],
		);
		let output = self.place(id, constraint);
		let still = self.static_position(parent, style, width, output.height);
		let along = |start: usize, end: usize, base: f32, room: f32, size: f32, still: f32| {
			let autos = [style.margin[start], style.margin[end]].map(|m| m.is_none());

			match (inset[start], inset[end]) {
				(Some(before), Some(after)) => {
					let free =
						(room - before - after - size - margin(start) - margin(end)).max(0.0);

					base + before
						+ margin(start)
						+ match autos {
							[true, true] => free / 2.0,
							[true, false] => free,
							_ => 0.0,
						}
				}
				(Some(before), None) => base + before + margin(start),
				(None, Some(after)) => base + room - after - margin(end) - size,
				(None, None) => still + margin(start),
			}
		};
		let rect = Rect::new(
			along(3, 1, block.x, block.width, width, still.x),
			along(0, 2, block.y, block.height, output.height, still.y),
			width,
			output.height,
		);

		self.node(id).layout.rect = rect;

		if let Some(owner) = owner {
			let right = rect.right() - block.x + self.style(owner).layout.border[3];
			let bottom = rect.bottom() - block.y + self.style(owner).layout.border[0];
			let extent = &mut self.node(owner).layout.extent;

			extent.width = extent.width.max(right);
			extent.height = extent.height.max(bottom);
		}
	}

	/// 位置の指定がないときの位置を、親の中身に1つだけあるものとして返す。
	fn static_position(
		&self,
		parent: NodeId,
		style: &LayoutStyle,
		width: f32,
		height: f32,
	) -> Point {
		let node = &self.tree.nodes[&parent];
		let own = &node.style.layout;
		let (rect, padding) = (node.layout.rect, node.layout.padding);
		let start = [padding[3] + own.border[3], padding[0] + own.border[0]];
		let end = [
			rect.width - padding[1] - own.border[1] - width,
			rect.height - padding[2] - own.border[2] - height,
		];
		let flex = own.display == crate::css::style::Display::Flex;
		let reverse = matches!(
			own.direction,
			Direction::RowReverse | Direction::ColumnReverse
		);
		let main = match own.justify_content.along(own.is_row(), reverse, false) {
			Justify::End if flex => 1.0,
			Justify::Center | Justify::Around | Justify::Evenly if flex => 0.5,
			_ => 0.0,
		};
		let main = if flex && reverse { 1.0 - main } else { main };
		let cross = match style.align_self.unwrap_or(own.align_items) {
			Align::End if flex => 1.0,
			Align::Center if flex => 0.5,
			_ => 0.0,
		};

		if own.display == crate::css::style::Display::Grid {
			let part = |align: Align| match align {
				Align::End => 1.0,
				Align::Center => 0.5,
				_ => 0.0,
			};
			let x = part(style.justify_self.unwrap_or(own.justify_items));
			let y = part(style.align_self.unwrap_or(own.align_items));

			return Point {
				x: start[0] + (end[0] - start[0]) * x,
				y: start[1] + (end[1] - start[1]) * y,
			};
		}

		let [x, y] = if own.is_row() {
			[main, cross]
		} else {
			[cross, main]
		};

		Point {
			x: start[0] + (end[0] - start[0]) * x,
			y: start[1] + (end[1] - start[1]) * y,
		}
	}
}
