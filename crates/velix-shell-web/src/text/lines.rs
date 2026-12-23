//! 段落を行に分け、各行の文字の位置を決める。

use std::ops::Range;

use unicode_linebreak::{BreakOpportunity, linebreaks};
use unicode_segmentation::UnicodeSegmentation;
use velix_platform::{Paragraph, TextAlign, TextStyle};

use super::measure::{CachedMeasure, Measure};

const ELLIPSIS: &str = "…";
/// 計測の誤差で、測ったとおりの幅に収まらなくなるのを防ぐ。
const TOLERANCE: f32 = 0.01;

/// 続けて描く、書式が同じ文字の並び。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Run {
	pub span: usize,
	/// 段落全体の文字列での範囲。
	pub range: Range<usize>,
	/// 段落の左端からの位置。
	pub x: f32,
	pub width: f32,
	/// 元の文字列の代わりに描く文字。省略記号だけに使う。
	pub replacement: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Line {
	/// 改行文字と、折り返しで消える行末の空白を含まない範囲。
	pub range: Range<usize>,
	/// 次の行の始まりまでを含む範囲。
	pub full_range: Range<usize>,
	pub runs: Vec<Run>,
	pub x: f32,
	pub width: f32,
	pub top: f32,
	pub height: f32,
	/// 段落の上端からの基線の位置。
	pub baseline: f32,
}

/// 段落の文字列と、各スパンが占める範囲。
pub(super) struct Source<'a> {
	pub text: String,
	pub spans: Vec<Range<usize>>,
	pub paragraph: &'a Paragraph,
	fallback: TextStyle,
}

impl<'a> Source<'a> {
	/// スパンをつなぐ。
	pub fn new(paragraph: &'a Paragraph) -> Self {
		let mut text = String::new();
		let mut spans = Vec::with_capacity(paragraph.spans.len());

		for span in &paragraph.spans {
			let start = text.len();

			text.push_str(&span.text);
			spans.push(start..text.len());
		}

		Self {
			text,
			spans,
			paragraph,
			fallback: TextStyle::default(),
		}
	}

	/// スパンの書式を返す。スパンのない段落では初期値を返す。
	fn style(&self, span: usize) -> &TextStyle {
		let span = self.paragraph.spans.get(span);

		span.map_or(&self.fallback, |span| &span.style)
	}

	/// 範囲を、書式が同じ部分に分ける。
	fn pieces(&self, range: Range<usize>) -> impl Iterator<Item = (usize, Range<usize>)> + '_ {
		self.spans
			.iter()
			.enumerate()
			.filter_map(move |(index, span)| {
				let start = span.start.max(range.start);
				let end = span.end.min(range.end);

				(start < end).then_some((index, start..end))
			})
	}

	/// 位置を含むスパンを返す。末尾の位置には最後のスパンを使う。
	fn span_at(&self, offset: usize) -> usize {
		let found = self.spans.iter().position(|span| offset < span.end);

		found.unwrap_or(self.spans.len().saturating_sub(1))
	}

	/// 範囲の幅を、書式ごとに測って足す。
	fn width<M: Measure>(&self, measure: &CachedMeasure<M>, range: Range<usize>) -> f32 {
		self.pieces(range)
			.map(|(span, part)| measure.width(self.style(span), &self.text[part]))
			.sum()
	}
}

/// 段落を行に分けて配置する。必ず1行以上を返す。
pub(super) fn break_lines<M: Measure>(
	source: &Source<'_>,
	measure: &CachedMeasure<M>,
	max_width: Option<f32>,
) -> Vec<Line> {
	let limit = max_width.filter(|_| source.paragraph.wrap);
	let ranges = split(source, measure, limit);
	let mut lines = Vec::with_capacity(ranges.len());
	let mut top = 0.0;

	for full_range in ranges {
		let line = place_line(source, measure, full_range, top);

		top += line.height;
		lines.push(line);
	}

	if let Some(max_width) = max_width
		&& source.paragraph.ellipsis
		&& !source.paragraph.wrap
	{
		for line in &mut lines {
			truncate(source, measure, line, max_width);
		}
	}

	align(source, measure, &mut lines, max_width);
	lines
}

/// 各行の範囲を決める。範囲には行末の空白と改行文字を含む。
fn split<M: Measure>(
	source: &Source<'_>,
	measure: &CachedMeasure<M>,
	limit: Option<f32>,
) -> Vec<Range<usize>> {
	let text = &source.text;
	let mut lines = Vec::new();
	let mut line_start = 0;
	let mut segment_start = 0;
	let mut width = 0.0;

	for (end, opportunity) in linebreaks(text) {
		let segment = &text[segment_start..end];
		let visible_end = segment_start + segment.trim_end().len();

		if let Some(limit) = limit {
			let visible = source.width(measure, segment_start..visible_end);

			if segment_start > line_start && width + visible > limit + TOLERANCE {
				lines.push(line_start..segment_start);
				line_start = segment_start;
				width = 0.0;
			}

			width +=
				visible + source.width(measure, visible_end..trim_newline(text, visible_end..end));
		}

		segment_start = end;

		// 文字列の末尾も Mandatory になるが、改行文字で終わるときだけ次の行がある。
		if opportunity == BreakOpportunity::Mandatory && ends_with_newline(&text[..end]) {
			lines.push(line_start..end);
			line_start = end;
			width = 0.0;
		}
	}

	lines.push(line_start..text.len());
	lines
}

/// 改行文字で終わるかを返す。
fn ends_with_newline(text: &str) -> bool {
	text.ends_with(is_newline)
}

/// 改行を強制する文字かを返す。
fn is_newline(character: char) -> bool {
	matches!(
		character,
		'\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}'
	)
}

/// 範囲の終わりを、改行文字の手前にする。
fn trim_newline(text: &str, range: Range<usize>) -> usize {
	range.start + text[range].trim_end_matches(is_newline).len()
}

/// 1行分の文字と高さを決める。揃えはまだ行わない。
fn place_line<M: Measure>(
	source: &Source<'_>,
	measure: &CachedMeasure<M>,
	full_range: Range<usize>,
	top: f32,
) -> Line {
	let has_newline = ends_with_newline(&source.text[full_range.clone()]);
	let end = trim_newline(&source.text, full_range.clone());
	// 折り返した行だけ行末の空白を消す。利用者が打った末尾の空白は残す。
	let wrapped = !has_newline && full_range.end < source.text.len();
	let end = if wrapped {
		full_range.start + source.text[full_range.start..end].trim_end().len()
	} else {
		end
	};
	let range = full_range.start..end;
	let mut runs = Vec::new();
	let mut x = 0.0;

	for (span, part) in source.pieces(range.clone()) {
		let width = measure.width(source.style(span), &source.text[part.clone()]);

		runs.push(Run {
			span,
			range: part,
			x,
			width,
			replacement: None,
		});
		x += width;
	}

	let (above, below) = line_extent(source, measure, &runs, range.start);

	Line {
		range,
		full_range,
		runs,
		x: 0.0,
		width: x,
		top,
		height: above + below,
		baseline: top + above,
	}
}

/// 行の基線より上と下の長さを求める。文字のない行でも、その位置の書式の高さを持つ。
fn line_extent<M: Measure>(
	source: &Source<'_>,
	measure: &CachedMeasure<M>,
	runs: &[Run],
	offset: usize,
) -> (f32, f32) {
	let empty = [source.span_at(offset)];
	let spans = runs.iter().map(|run| run.span);
	let spans = spans.chain(empty.into_iter().filter(|_| runs.is_empty()));

	spans.fold((0.0, 0.0), |(above, below): (f32, f32), span| {
		let style = source.style(span);
		let metrics = measure.metrics(style);
		let content = metrics.ascent + metrics.descent;
		// CSS と同じく、行の高さとの差を上下に半分ずつ分ける。
		let leading = style.line_height.map_or(0.0, |height| height - content) / 2.0;

		(
			above.max(metrics.ascent + leading),
			below.max(metrics.descent + leading),
		)
	})
}

/// 幅に収まらない行の末尾を省略記号に置き換える。
fn truncate<M: Measure>(
	source: &Source<'_>,
	measure: &CachedMeasure<M>,
	line: &mut Line,
	max_width: f32,
) {
	if line.width <= max_width + TOLERANCE {
		return;
	}

	while let Some(run) = line.runs.pop() {
		let style = source.style(run.span);
		let mark = measure.width(style, ELLIPSIS);
		let room = max_width - run.x - mark;
		let text = &source.text[run.range.clone()];
		let kept = fitting_prefix(text, room, |part| measure.width_once(style, part));

		if kept == 0 && !line.runs.is_empty() {
			continue;
		}

		let end = run.range.start + kept;
		let width = measure.width_once(style, &text[..kept]);

		if kept > 0 {
			line.runs.push(Run {
				range: run.range.start..end,
				width,
				..run.clone()
			});
		}

		line.runs.push(Run {
			range: end..end,
			x: run.x + width,
			width: mark,
			replacement: Some(ELLIPSIS),
			..run.clone()
		});
		line.width = run.x + width + mark;
		line.range.end = end;
		return;
	}
}

/// `room` に収まる先頭部分の長さを、文字の途中で切らないように返す。
fn fitting_prefix(text: &str, room: f32, width: impl Fn(&str) -> f32) -> usize {
	let mut ends: Vec<usize> = text
		.grapheme_indices(true)
		.map(|(start, _)| start)
		.collect();

	ends.push(text.len());
	let count = ends.partition_point(|&end| width(&text[..end]) <= room + TOLERANCE);

	ends[count.saturating_sub(1)]
}

/// 行を左右に動かして揃える。幅の指定がなければ、最も長い行を基準にする。
fn align<M: Measure>(
	source: &Source<'_>,
	measure: &CachedMeasure<M>,
	lines: &mut [Line],
	max_width: Option<f32>,
) {
	let widest = lines.iter().map(|line| line.width).fold(0.0, f32::max);
	let container = max_width.unwrap_or(widest).max(widest);
	let text_len = source.text.len();

	for line in lines {
		let free = container - line.width;
		let offset = match source.paragraph.align {
			TextAlign::Start => 0.0,
			TextAlign::Center => free / 2.0,
			TextAlign::End => free,
			TextAlign::Justify => {
				let wrapped =
					line.range.end < line.full_range.end || line.full_range.end < text_len;
				let ends_paragraph =
					ends_with_newline(&source.text[line.full_range.clone()]) || !wrapped;

				if !ends_paragraph && max_width.is_some() {
					justify(source, measure, line, free);
				}

				0.0
			}
		};

		line.x = offset;

		for run in &mut line.runs {
			run.x += offset;
		}
	}
}

/// 行を区切れる位置に空きを均等に配る。
fn justify<M: Measure>(
	source: &Source<'_>,
	measure: &CachedMeasure<M>,
	line: &mut Line,
	free: f32,
) {
	let text = &source.text[line.range.clone()];
	let mut starts: Vec<usize> = linebreaks(text)
		.map(|(end, _)| line.range.start + end)
		.collect();

	starts.pop();

	if starts.is_empty() || free <= 0.0 {
		return;
	}

	let gap = free / starts.len() as f32;
	let mut runs = Vec::new();
	let mut x = 0.0;
	let mut start = line.range.start;

	starts.push(line.range.end);

	for end in starts {
		for (span, range) in source.pieces(start..end) {
			let width = measure.width(source.style(span), &source.text[range.clone()]);

			runs.push(Run {
				span,
				range,
				x,
				width,
				replacement: None,
			});
			x += width;
		}

		x += gap;
		start = end;
	}

	line.runs = runs;
	line.width += free;
}
