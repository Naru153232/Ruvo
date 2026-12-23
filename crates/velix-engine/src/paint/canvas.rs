//! `canvas` 要素の図形を、すべてのホストが持つ描画命令に変える。
//!
//! 新しい種類の描画命令を増やさないので、CPU、GPU、Canvas 2Dのどの描画先でも同じ形になる。

use velix_platform::{
	Color, Command, Paragraph, Point, Rect, RoundedRect, Span, TextAlign, Transform,
};

use super::{Painter, boxes};
use crate::canvas::{Align, Ink, Item, Shape};
use crate::css::style::Style;
use crate::tree::{Node, Tree};

impl Painter<'_> {
	/// 図形を書かれた順に描く。余白の内側からはみ出した部分は見せない。
	pub(super) fn canvas(&mut self, node: &Node, style: &Style, rect: Rect) {
		let Some(element) = node.element() else {
			return;
		};

		if element.drawing.is_empty() {
			return;
		}

		let area = boxes::content_shape(node, style, rect);

		self.commands.push(Command::PushClip(area));

		for item in &element.drawing {
			self.canvas_item(item, node, style, area.rect);
		}

		self.commands.push(Command::PopClip);
	}

	/// 図形を1つ描く。
	fn canvas_item(&mut self, item: &Item, node: &Node, style: &Style, area: Rect) {
		if item.opacity <= 0.0 {
			return;
		}

		let faded = item.opacity < 1.0;

		if faded {
			self.commands.push(Command::PushOpacity(item.opacity));
		}

		match &item.shape {
			Shape::Box {
				shape,
				fill,
				stroke,
			} => {
				let shape = moved(shape, area);

				if let Some(ink) = fill {
					self.fill(shape, color_of(*ink, style));
				}

				if let Some((ink, width)) = stroke {
					self.outline(shape, *width, color_of(*ink, style));
				}
			}
			Shape::Line {
				from,
				to,
				width,
				round,
				ink,
			} => {
				let (from, to) = (offset(*from, area), offset(*to, area));

				self.line(from, to, *width, *round, color_of(*ink, style));
			}
			Shape::Text { .. } => self.canvas_text(&item.shape, style, area),
			Shape::Image { source, shape } => {
				let shape = moved(shape, area);

				if let Some(id) = image_id(self.tree, node, source) {
					self.commands.push(Command::Image {
						id,
						rect: shape.rect,
						clip: shape,
					});
				}
			}
		}

		if faded {
			self.commands.push(Command::PopOpacity);
		}
	}

	/// 図形の辺を中央とする線を引く。
	fn outline(&mut self, shape: RoundedRect, width: f32, color: Color) {
		if width <= 0.0 || color.is_transparent() {
			return;
		}

		let half = width / 2.0;
		let outer = grown(&shape, half);

		// 線が太くて内側が残らなければ、全体を塗る。
		if shape.rect.width <= width || shape.rect.height <= width {
			return self.fill(outer, color);
		}

		self.commands.push(Command::Ring {
			outer,
			inner: grown(&shape, -half),
			color,
		});
	}

	/// 2点を結ぶ線を引く。端を丸めると、点の外側へ太さの半分だけ伸びる。
	fn line(&mut self, from: Point, to: Point, width: f32, round: bool, color: Color) {
		if width <= 0.0 || color.is_transparent() {
			return;
		}

		let (x, y) = (to.x - from.x, to.y - from.y);
		let long = x.hypot(y);
		let half = width / 2.0;

		if round {
			let turned =
				Transform::translate(from.x, from.y).then_inner(&Transform::rotate(y.atan2(x)));
			let bar = RoundedRect {
				rect: Rect::new(-half, -half, long + width, width),
				radii: [half; 4],
			};

			self.commands.push(Command::PushTransform(turned));
			self.fill(bar, color);
			self.commands.push(Command::PopTransform);
			return;
		}

		if long <= 0.0 {
			return;
		}

		// 線の向きに直交する、太さの半分のずれ。
		let (across, down) = (-y / long * half, x / long * half);
		let corner = |point: Point, side: f32| Point {
			x: point.x + across * side,
			y: point.y + down * side,
		};

		self.commands.push(Command::Quad {
			points: [
				corner(from, 1.0),
				corner(to, 1.0),
				corner(to, -1.0),
				corner(from, -1.0),
			],
			color,
		});
	}

	/// 文字を描く。図形と位置がずれないよう、OSの文字サイズの倍率は掛けない。
	fn canvas_text(&mut self, shape: &Shape, style: &Style, area: Rect) {
		let Shape::Text {
			at,
			text,
			ink,
			size,
			weight,
			align,
		} = shape
		else {
			return;
		};
		let mut font = style.text.font.clone();

		font.color = color_of(*ink, style);

		if let Some(size) = size {
			// 要素の文字の大きさに合わせた行の高さは、別の大きさでは使えない。
			font.size = *size;
			font.line_height = None;
		}

		if let Some(weight) = weight {
			font.weight = *weight;
		}

		if text.is_empty() || font.size <= 0.0 || font.color.is_transparent() {
			return;
		}

		let paragraph = Paragraph {
			spans: vec![Span {
				text: text.clone(),
				style: font,
			}],
			align: TextAlign::Start,
			wrap: false,
			ellipsis: false,
		};
		let layout = self.text.layout(&paragraph, None);
		let width = layout.size().width;
		let mut origin = offset(*at, area);

		origin.x -= match align {
			Align::Start => 0.0,
			Align::Center => width / 2.0,
			Align::End => width,
		};

		layout.draw(origin, &mut self.commands);
	}
}

/// 使う色を決める。
fn color_of(ink: Ink, style: &Style) -> Color {
	match ink {
		Ink::Current => style.color(),
		Ink::Fixed(color) => color,
	}
}

/// 要素の中の点を、画面の中の点にする。
fn offset(point: Point, area: Rect) -> Point {
	Point {
		x: point.x + area.x,
		y: point.y + area.y,
	}
}

/// 要素の中の図形を、画面の中へ移す。
fn moved(shape: &RoundedRect, area: Rect) -> RoundedRect {
	RoundedRect {
		rect: shape.rect.offset(area.x, area.y),
		..*shape
	}
}

/// 図形を外側へ広げる。負の値なら縮める。角の丸くない図形は、角を尖らせたままにする。
fn grown(shape: &RoundedRect, by: f32) -> RoundedRect {
	let rect = shape.rect;

	RoundedRect {
		rect: Rect::new(
			rect.x - by,
			rect.y - by,
			rect.width + by * 2.0,
			rect.height + by * 2.0,
		),
		radii: shape.radii.map(|radius| match radius {
			0.0 => 0.0,
			radius => (radius + by).max(0.0),
		}),
	}
}

/// 読み込みの済んだ画像の番号を返す。SDKは、使う画像を見えない `image` として中に置く。
fn image_id(tree: &Tree, node: &Node, source: &str) -> Option<velix_platform::ImageId> {
	node.children.iter().find_map(|child| {
		let image = tree.get(*child)?.element()?.image.as_ref()?;

		(image.source == source && image.size.is_some()).then_some(image.id)
	})
}
