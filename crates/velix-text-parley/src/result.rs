//! 配置が済んだ文字の計測と、描画命令への変換。

use std::ops::Range;

use parley::{
	Affinity, BoundingBox, Cursor, GlyphRun, Layout, Line, PositionedLayoutItem, Selection,
};
use velix_platform::{
	Brush, Color, Command, FontData, Glyph, GlyphRun as Glyphs, Point, Rect, Size, TextLayout,
	TextPosition, TextStep,
};

/// 幅に収まらない行の末尾に置く省略記号。
pub const ELLIPSIS: &str = "…";

/// 1行の末尾を省略記号に置き換えた所。
pub struct Cut {
	/// 元の文字列での、隠した範囲。
	pub hidden: Range<usize>,
}

/// 配置の結果。
pub struct ParleyLayout {
	layout: Layout<Color>,
	/// 省略した所を、前から順に持つ。配置した文字列は、その分だけ元の文字列と違う。
	cuts: Vec<Cut>,
}

impl ParleyLayout {
	/// 行に分け終えた配置から作る。
	pub fn new(layout: Layout<Color>, cuts: Vec<Cut>) -> Self {
		Self { layout, cuts }
	}

	/// 元の文字列の位置を、配置した文字列の位置に直す。隠した文字は、省略記号の後にあるとみなす。
	fn shown(&self, offset: usize) -> usize {
		let mut shown = offset;

		for Cut { hidden } in &self.cuts {
			if offset <= hidden.start {
				break;
			}

			shown = shown - (offset.min(hidden.end) - hidden.start) + ELLIPSIS.len();
		}

		shown
	}

	/// 配置した文字列の位置を、元の文字列の位置に直す。省略記号の後は、隠した範囲の終わりにする。
	fn original(&self, shown: usize) -> usize {
		let mut original = shown;

		for Cut { hidden } in &self.cuts {
			if original <= hidden.start {
				break;
			}

			original = (original + hidden.len())
				.saturating_sub(ELLIPSIS.len())
				.max(hidden.end);
		}

		original
	}

	/// 位置を Parley のカーソルにする。
	fn cursor(&self, position: TextPosition) -> Cursor {
		let affinity = match position.line_end {
			true => Affinity::Upstream,
			false => Affinity::Downstream,
		};

		Cursor::from_byte_index(&self.layout, self.shown(position.offset), affinity)
	}
}

/// 行の文字ごとの始まりと幅を、読む順に返す。
pub fn advances(line: &Line<'_, Color>) -> Vec<(usize, f32)> {
	let clusters = line.runs().flat_map(|run| run.clusters());
	let mut advances: Vec<_> = clusters
		.map(|cluster| (cluster.text_range().start, cluster.advance()))
		.collect();

	// 書く向きの混ざった行は、見た目の順に並んでいる。
	advances.sort_by_key(|(start, _)| *start);
	advances
}

/// 行の範囲から、末尾の改行文字を除いた終わりを返す。
pub fn visible_end(text: &str, range: Range<usize>) -> usize {
	let is_newline = |character| {
		matches!(
			character,
			'\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}'
		)
	};

	range.start + text[range].trim_end_matches(is_newline).len()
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
		let cursor =
			Cursor::from_byte_index(&self.layout, self.shown(offset), Affinity::Downstream);

		rect(cursor.geometry(&self.layout, 0.0))
	}

	/// 点に近い境界を返す。
	fn offset_at(&self, point: Point) -> usize {
		self.original(Cursor::from_point(&self.layout, point.x, point.y).index())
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
			offset: self.original(moved.index()),
			line_end: moved.affinity() == Affinity::Upstream,
		})
	}

	/// 範囲を覆う矩形を行ごとに返す。
	fn selection(&self, range: Range<usize>) -> Vec<Rect> {
		let cursor = |index| Cursor::from_byte_index(&self.layout, index, Affinity::Downstream);
		let selection = Selection::new(
			cursor(self.shown(range.start)),
			cursor(self.shown(range.end)),
		);
		let parts = selection.geometry(&self.layout).into_iter();

		parts.map(|(area, _)| rect(area)).collect()
	}
}
