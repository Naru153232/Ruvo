//! 中身だけで決まる幅を求める。

use velix_platform::NodeId;

use super::{Edges, Item, Layouter, outer_size, ratio_width};
use crate::css::style::{ContainerType, Display, LayoutStyle, Outer, Overflow, Style, Wrap};

/// 求める幅の種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Fit {
	/// できるだけ折り返した幅。
	Min,
	/// 折り返さない幅。
	Max,
}

/// `input` の、幅の指定がないときの中身の幅。
const INPUT_WIDTH: f32 = 160.0;

impl Layouter<'_> {
	/// `available` に収まるように、中身に合わせた幅を返す。
	pub(super) fn fit_width(&mut self, id: NodeId, item: Item, available: f32) -> f32 {
		let max = self.item_width(id, item, Fit::Max);

		if max <= available {
			return max;
		}

		self.item_width(id, item, Fit::Min).max(available)
	}

	/// 子の、中身で決まる幅を返す。余白と枠線を含み、外側の余白は含まない。
	pub(super) fn item_width(&mut self, parent: NodeId, item: Item, fit: Fit) -> f32 {
		match item {
			Item::Node(id) => self.content_width(id, fit),
			Item::Run(index) => {
				let node = self.tree.nodes.get_mut(&parent);
				let run = &mut node.expect("配置中の要素は残る").layout.runs[index];

				match fit {
					Fit::Min if run.paragraph.wrap => run.layout(self.text, Some(0.0)).size().width,
					_ => run.natural_size(self.text).width,
				}
			}
		}
	}

	/// 自分の `width` を使わずに、中身で決まる幅を返す。
	pub(super) fn content_width(&mut self, id: NodeId, fit: Fit) -> f32 {
		let cache = &self.tree.nodes[&id].layout.cache;
		let known = match fit {
			Fit::Min => cache.min_width,
			Fit::Max => cache.max_width,
		};

		if let Some(width) = known {
			return width;
		}

		let style = self.style(id);
		// 割合の余白は、まだ幅が決まらないので0とみなす。
		let edges = Edges::new(&style.layout, 0.0).x();
		let width = edges + self.inner_width(id, &style, fit);
		let cache = &mut self.node(id).layout.cache;

		*match fit {
			Fit::Min => &mut cache.min_width,
			Fit::Max => &mut cache.max_width,
		} = Some(width);
		width
	}

	/// 余白と枠線を除いた、中身の幅を返す。
	fn inner_width(&mut self, id: NodeId, style: &Style, fit: Fit) -> f32 {
		let element = self.tree.nodes[&id].element();

		match element.map(|element| (&*element.tag, &element.image)) {
			Some(("input" | "textarea", _)) => return INPUT_WIDTH,
			Some(("image" | "svg", image)) => {
				let size = image.as_ref().and_then(|image| image.size);

				return size.map_or(0.0, |size| size.width);
			}
			_ => {}
		}

		// コンテナの幅は、中身に影響されない。
		if style.layout.container != ContainerType::Normal {
			return 0.0;
		}

		if style.layout.display == Display::Grid {
			return self.grid_width(id, &style.layout, fit);
		}

		let items = self.items(id);
		let row = style.layout.is_row();
		let gap = style.layout.column_gap.resolve(0.0);
		let sum = row && (fit == Fit::Max || style.layout.wrap == Wrap::NoWrap);
		let mut total: f32 = 0.0;
		let mut count = 0;

		// 行に並べる子は、続いている分の幅を足す。
		if fit == Fit::Max && style.layout.display == Display::Block && self.has_inline_box(id) {
			let mut line: f32 = 0.0;

			for item in items.iter() {
				let Some(width) = self.contribution(id, *item, fit) else {
					continue;
				};
				let alone = matches!(item, Item::Node(child)
					if self.tree.nodes[child].style.layout.outer == Outer::Block);

				line = if alone { 0.0 } else { line + width };
				total = total.max(line).max(width);
			}

			return total;
		}

		for item in items.iter() {
			let Some(width) = self.contribution(id, *item, fit) else {
				continue;
			};

			total = if sum { total + width } else { total.max(width) };
			count += 1;
		}

		match sum && count > 1 {
			true => total + gap * (count - 1) as f32,
			false => total,
		}
	}

	/// 縦横比から決めた幅を、中身が収まる幅まで広げる。最小の幅の指定があれば広げない。
	/// 画像は中身ごと拡大縮小するので広げない。
	pub(super) fn at_least_content(
		&mut self,
		parent: NodeId,
		item: Item,
		style: &LayoutStyle,
		width: f32,
	) -> f32 {
		let is_image = match item {
			Item::Node(id) => self.is_image(id),
			Item::Run(_) => false,
		};

		if is_image || style.min_width.is_some() || style.overflow_x != Overflow::Visible {
			return width;
		}

		width.max(self.item_width(parent, item, Fit::Min))
	}

	/// 子が親の幅に加える大きさを、外側の余白も含めて返す。並びから外れた子は `None`。
	pub(super) fn contribution(&mut self, parent: NodeId, item: Item, fit: Fit) -> Option<f32> {
		let Item::Node(id) = item else {
			return Some(self.item_width(parent, item, fit));
		};
		let style = self.style(id);
		let ratio = self.aspect_ratio(id, &style);
		let style = &style.layout;

		if style.is_out_of_flow() {
			return None;
		}

		let edges = Edges::new(style, 0.0);
		let size = |length| outer_size(length, None, style.border_box, edges.x());
		let height = outer_size(style.height, None, style.border_box, edges.y());
		let from_ratio = height.zip(ratio);
		let width = size(style.width)
			.or_else(|| {
				let (height, ratio) = from_ratio?;

				let width = ratio_width(style, ratio, height, [edges.x(), edges.y()]);

				Some(self.at_least_content(parent, item, style, width))
			})
			.unwrap_or_else(|| self.content_width(id, fit));
		// 横に並ぶ子は、縮まないなら `flex-basis` より小さく、伸びないならそれより大きくならない。
		let basis = size(style.basis).filter(|_| {
			let layout = &self.tree.nodes[&parent].style.layout;

			layout.is_row() && !style.basis_percent
		});
		let width = match basis {
			Some(basis) => {
				let least = if style.shrink == 0.0 { basis } else { 0.0 };
				let most = if style.grow > 0.0 {
					f32::INFINITY
				} else if style.min_width.is_some() || style.overflow_x != Overflow::Visible {
					basis
				} else {
					// 最小の指定がなければ、中身が収まる幅より小さくならない。
					basis.max(self.content_width(id, Fit::Min))
				};

				width.min(most).max(least)
			}
			None => width,
		};
		let width = width
			.min(size(style.max_width).unwrap_or(f32::INFINITY))
			.max(size(style.min_width).unwrap_or(0.0));
		let margin = |side: usize| style.margin[side].map_or(0.0, |length| length.px);

		Some(width + margin(1) + margin(3))
	}
}
