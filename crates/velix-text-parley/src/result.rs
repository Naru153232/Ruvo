//! 配置が済んだ文字の計測と、描画命令への変換。

use std::ops::Range;

use parley::{Affinity, BoundingBox, Cursor, GlyphRun, Layout, PositionedLayoutItem, Selection};
use velix_platform::{
	Brush, Color, Command, FontData, Glyph, GlyphRun as Glyphs, Point, Rect, Size, TextLayout,
	TextPosition, TextStep,
};

/// 配置の結果。
pub struct ParleyLayout {
	layout: Layout<Color>,
	/// 元の文字列の長さ。末尾を「…」にした段落では、配置した長さと違う。
	length: usize,
}

impl ParleyLayout {
	/// 行に分け終えた配置から作る。
	pub fn new(layout: Layout<Color>, length: usize) -> Self {
		Self { layout, length }
	}

	/// 位置を Parley のカーソルにする。
	fn cursor(&self, position: TextPosition) -> Cursor {
		let affinity = match position.line_end {
			true => Affinity::Upstream,
			false => Affinity::Downstream,
		};

		Cursor::from_byte_index(&self.layout, position.offset, affinity)
	}
}

/// Parleyの矩形を変換する。
fn rect(area: BoundingBox) -> Rect {
	Rect::new(
		area.x0 as f32,
		area.y0 as f32,
		(area.x1 - area.x0) as f32,
		(area.y1 - area.y0) as f32,
	)
}

/// 同じ書式の字形の並びと、下線、取り消し線を描く。
fn draw_run(run: &GlyphRun<'_, Color>, origin: Point, commands: &mut Vec<Command>) {
	let style = run.style();
	let shaped = run.run();
	let metrics = shaped.font_metrics();
	let baseline = origin.y + run.baseline();
	let mut line = |color: Color, offset: f32, size: f32| {
		commands.push(Command::Fill {
			shape: Rect::new(
				origin.x + run.offset(),
				baseline - offset,
				run.advance(),
				size.max(1.0),
			)
			.into(),
			brush: Brush::Solid(color),
		});
	};

	if let Some(underline) = &style.underline {
		let offset = underline.offset.unwrap_or(metrics.underline_offset);
		let size = underline.size.unwrap_or(metrics.underline_size);

		line(underline.brush, offset, size);
	}

	if let Some(strike) = &style.strikethrough {
		let offset = strike.offset.unwrap_or(metrics.strikethrough_offset);
		let size = strike.size.unwrap_or(metrics.strikethrough_size);

		line(strike.brush, offset, size);
	}

	let font = shaped.font();
	let (bytes, id) = font.data.clone().into_raw_parts();
	let synthesis = shaped.synthesis();
	let coords = shaped
		.normalized_coords()
		.iter()
		.map(|coord| coord.to_bits());
	let glyphs = run.positioned_glyphs().map(|glyph| Glyph {
		id: glyph.id,
		x: origin.x + glyph.x,
		y: origin.y + glyph.y,
	});

	commands.push(Command::Glyphs(Glyphs {
		font: FontData {
			id,
			index: font.index,
			bytes,
		},
		font_size: shaped.font_size(),
		color: style.brush,
		coords: coords.collect(),
		skew: synthesis.skew().unwrap_or(0.0),
		embolden: synthesis.embolden(),
		glyphs: glyphs.collect(),
	}));
}

impl TextLayout for ParleyLayout {
	/// 末尾の空白を除いた幅と、全行の高さを返す。
	fn size(&self) -> Size {
		Size {
			width: self.layout.width(),
			height: self.layout.height(),
		}
	}

	/// 1行目の基線を返す。
	fn baseline(&self) -> f32 {
		self.layout.first_baseline().unwrap_or(0.0)
	}

	/// 字形と下線を描く。
	fn draw(&self, origin: Point, commands: &mut Vec<Command>) {
		for line in self.layout.lines() {
			for item in line.items() {
				if let PositionedLayoutItem::GlyphRun(run) = item {
					draw_run(&run, origin, commands);
				}
			}
		}
	}

	/// キャレットの矩形を返す。
	fn caret(&self, offset: usize) -> Rect {
		let cursor = Cursor::from_byte_index(&self.layout, offset, Affinity::Downstream);

		rect(cursor.geometry(&self.layout, 0.0))
	}

	/// 点に近い境界を返す。
	fn offset_at(&self, point: Point) -> usize {
		let index = Cursor::from_point(&self.layout, point.x, point.y).index();

		match self.length {
			0 => index,
			length => index.min(length),
		}
	}

	/// 折り返した位置では、指定した側の行にあるキャレットの矩形を返す。
	fn caret_at(&self, position: TextPosition) -> Rect {
		rect(self.cursor(position).geometry(&self.layout, 0.0))
	}

	/// 点に近い境界を、どちらの行かも含めて返す。
	fn position_at(&self, point: Point) -> TextPosition {
		let cursor = Cursor::from_point(&self.layout, point.x, point.y);

		TextPosition {
			offset: self.offset_at(point),
			line_end: cursor.affinity() == Affinity::Upstream,
		}
	}

	/// 見た目の左右か、行の端へ動かす。
	fn step(&self, from: TextPosition, step: TextStep) -> Option<TextPosition> {
		let cursor = self.cursor(from);
		let selection = Selection::new(cursor, cursor);

		let moved = match step {
			TextStep::Left => cursor.previous_visual(&self.layout),
			TextStep::Right => cursor.next_visual(&self.layout),
			TextStep::WordLeft => cursor.previous_visual_word(&self.layout),
			TextStep::WordRight => cursor.next_visual_word(&self.layout),
			TextStep::LineStart => selection.line_start(&self.layout, false).focus(),
			TextStep::LineEnd => selection.line_end(&self.layout, false).focus(),
		};

		Some(TextPosition {
			offset: moved.index().min(self.length),
			line_end: moved.affinity() == Affinity::Upstream,
		})
	}

	/// 範囲を覆う矩形を行ごとに返す。
	fn selection(&self, range: Range<usize>) -> Vec<Rect> {
		let cursor = |index| Cursor::from_byte_index(&self.layout, index, Affinity::Downstream);
		let selection = Selection::new(cursor(range.start), cursor(range.end));
		let parts = selection.geometry(&self.layout).into_iter();

		parts.map(|(area, _)| rect(area)).collect()
	}
}
