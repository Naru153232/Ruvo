//! 配置した段落の描画命令、キャレット、選択範囲を求める。

use std::ops::Range;
use std::rc::Rc;

use unicode_segmentation::UnicodeSegmentation;
use velix_platform::{
	Command, Paragraph, Point, Rect, Size, TextLayout, TextPosition, TextRun, TextStyle,
};

use super::lines::{Line, Run};
use super::measure::{CachedMeasure, Measure};

/// 配置済みの段落。位置を問われたときだけ、文字の途中までの幅を測る。
pub(super) struct BrowserLayout<M> {
	pub text: String,
	pub paragraph: Paragraph,
	pub lines: Vec<Line>,
	pub measure: Rc<CachedMeasure<M>>,
}

impl<M: Measure> BrowserLayout<M> {
	/// まとまりの書式を返す。まとまりは必ずスパンから作られる。
	fn style(&self, run: &Run) -> &TextStyle {
		&self.paragraph.spans[run.span].style
	}

	/// 行の中の文字の位置を、段落の左端からの距離に直す。
	fn x_in_line(&self, line: &Line, offset: usize) -> f32 {
		let Some(run) = (line.runs.iter()).find(|run| offset <= run.range.end) else {
			return line.x + line.width;
		};

		if offset <= run.range.start {
			return run.x;
		}

		if offset == run.range.end {
			return run.x + run.width;
		}

		let before = &self.text[run.range.start..offset];

		run.x + self.measure.width_once(self.style(run), before)
	}

	/// 文字の位置がある行の番号を返す。行の境目の位置は次の行に属する。
	fn line_of(&self, offset: usize) -> usize {
		let index = self
			.lines
			.partition_point(|line| line.full_range.end <= offset);

		index.min(self.lines.len() - 1)
	}

	/// 縦の位置にある行の番号を返す。範囲の外では、最も近い行にする。
	fn line_at(&self, y: f32) -> usize {
		let index = self
			.lines
			.partition_point(|line| line.top + line.height <= y);

		index.min(self.lines.len() - 1)
	}

	/// 行の末尾が、折り返しだけで次の行の先頭と同じ位置になるかを返す。改行文字や、消した空白が
	/// 間にある行では、末尾と次の行の先頭が別の位置になる。
	fn shares_end(&self, index: usize) -> bool {
		let line = &self.lines[index];

		index + 1 < self.lines.len() && line.range.end == line.full_range.end
	}

	/// 行の中でのキャレットの矩形を返す。
	fn caret_in_line(&self, line: &Line, offset: usize) -> Rect {
		Rect::new(self.x_in_line(line, offset), line.top, 0.0, line.height)
	}
}

impl<M: Measure> TextLayout for BrowserLayout<M> {
	/// 最も長い行の幅と、全行の高さを返す。
	fn size(&self) -> Size {
		let width = self.lines.iter().map(|line| line.width).fold(0.0, f32::max);
		let height = self.lines.iter().map(|line| line.height).sum();

		Size { width, height }
	}

	/// 1行目の基線を返す。
	fn baseline(&self) -> f32 {
		self.lines[0].baseline
	}

	/// 文字列のままの描画命令を加える。
	fn draw(&self, origin: Point, commands: &mut Vec<Command>) {
		for line in &self.lines {
			for run in &line.runs {
				let text = run.replacement.unwrap_or(&self.text[run.range.clone()]);

				commands.push(Command::Text(TextRun {
					text: text.to_owned(),
					style: self.style(run).clone(),
					origin: Point {
						x: origin.x + run.x,
						y: origin.y + line.baseline,
					},
				}));
			}
		}
	}

	/// 幅0の矩形を返す。
	fn caret(&self, offset: usize) -> Rect {
		let offset = floor_boundary(&self.text, offset);

		self.caret_in_line(&self.lines[self.line_of(offset)], offset)
	}

	/// 折り返した位置では、指定した側の行にあるキャレットの矩形を返す。
	fn caret_at(&self, position: TextPosition) -> Rect {
		let offset = floor_boundary(&self.text, position.offset);
		let index = self.line_of(offset);
		let is_previous_end = position.line_end
			&& index > 0
			&& self.lines[index].full_range.start == offset
			&& self.shares_end(index - 1);
		let index = if is_previous_end { index - 1 } else { index };

		self.caret_in_line(&self.lines[index], offset)
	}

	/// 行を縦の位置で選び、その中で最も近い文字の境界を返す。
	fn offset_at(&self, point: Point) -> usize {
		let line = &self.lines[self.line_at(point.y)];
		let Some(run) = (line.runs.iter()).find(|run| point.x < run.x + run.width) else {
			return line.range.end;
		};
		let text = &self.text[run.range.clone()];
		let mut ends: Vec<usize> = text.grapheme_indices(true).map(|(at, _)| at).collect();

		ends.push(text.len());
		let x_of = |end: usize| run.x + self.measure.width_once(self.style(run), &text[..end]);
		let after = ends.partition_point(|&end| x_of(end) <= point.x);
		let next = ends[after.min(ends.len() - 1)];
		let previous = ends[after.saturating_sub(1)];
		let nearest = if point.x - x_of(previous) < x_of(next) - point.x {
			previous
		} else {
			next
		};

		run.range.start + nearest
	}

	/// 点に最も近い文字の境界を、どちらの行かも含めて返す。
	fn position_at(&self, point: Point) -> TextPosition {
		let offset = self.offset_at(point);
		let index = self.line_at(point.y);

		TextPosition {
			offset,
			line_end: self.shares_end(index) && offset == self.lines[index].range.end,
		}
	}

	/// 行ごとに、選択した部分を覆う矩形を返す。
	fn selection(&self, range: Range<usize>) -> Vec<Rect> {
		let start = floor_boundary(&self.text, range.start);
		let end = floor_boundary(&self.text, range.end);

		(self.lines.iter())
			.filter(|line| start < line.full_range.end && end > line.full_range.start)
			.map(|line| {
				let left = self.x_in_line(line, start.max(line.range.start).min(line.range.end));
				let right = self.x_in_line(line, end.min(line.range.end).max(line.range.start));

				Rect::new(left, line.top, (right - left).max(0.0), line.height)
			})
			.filter(|rect| rect.width > 0.0)
			.collect()
	}
}

/// 文字の途中や範囲外の位置を、その手前の境界に直す。
fn floor_boundary(text: &str, offset: usize) -> usize {
	let mut offset = offset.min(text.len());

	while !text.is_char_boundary(offset) {
		offset -= 1;
	}

	offset
}
