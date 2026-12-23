//! キャレットを見た目の左右へ動かす。書く向きの混ざった行では、文字の順と見た目の順が違う。
//!
//! 主な機能
//! - 1文字ずつの移動と、まとまりや行をまたぐ移動
//! - 単語ごとの移動
//! - 行を読み始める側と読み終える側への移動

use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;
use velix_platform::{TextPosition, TextStep};

use super::lines::{Line, Run};
use super::measure::Measure;
use super::query::BrowserLayout;

/// 1回の移動の結果。
struct Moved {
	to: TextPosition,
	/// 通り過ぎた文字。改行だけを越えたときは `None`。
	passed: Option<Range<usize>>,
}

impl<M: Measure> BrowserLayout<M> {
	/// `from` から動かした先を返す。動けなければ `from` のまま返す。
	pub fn moved(&self, from: TextPosition, step: TextStep) -> TextPosition {
		let line = self.line_of_position(from);

		match step {
			TextStep::Left => self
				.by_character(from, false)
				.map_or(from, |moved| moved.to),
			TextStep::Right => self.by_character(from, true).map_or(from, |moved| moved.to),
			TextStep::WordLeft => self.by_word(from, false),
			TextStep::WordRight => self.by_word(from, true),
			TextStep::LineStart => self.start_of_line(line),
			TextStep::LineEnd => self.end_of_line(line),
		}
	}

	/// 行を読み始める位置を返す。
	fn start_of_line(&self, index: usize) -> TextPosition {
		TextPosition {
			offset: self.lines[index].range.start,
			line_end: false,
		}
	}

	/// 行を読み終える位置を返す。
	fn end_of_line(&self, index: usize) -> TextPosition {
		TextPosition {
			offset: self.lines[index].range.end,
			line_end: self.shares_end(index),
		}
	}

	/// 見た目で隣の文字へ動かす。文字列の端では `None`。
	fn by_character(&self, from: TextPosition, to_right: bool) -> Option<Moved> {
		let index = self.line_of_position(from);
		let line = &self.lines[index];
		let Some(current) = self.run_at(line, from.offset, from.line_end) else {
			// 行末の消した空白の中からは、見えている文字の端か次の行へ移る。
			let is_forward = to_right != line.is_rtl();

			if is_forward || line.runs.is_empty() {
				return self.across_lines(from, index, to_right);
			}

			return Some(Moved {
				to: self.end_of_line(index),
				passed: None,
			});
		};

		if let Some(moved) = self.inside(&line.runs[current], from.offset, to_right) {
			return Some(moved);
		}

		let Some(next) = neighbor(line, current, to_right) else {
			return self.across_lines(from, index, to_right);
		};
		// 隣のまとまりへは、近い側の端から入る。
		let edge = if to_right != next.is_rtl() {
			next.range.start
		} else {
			next.range.end
		};

		self.inside(next, edge, to_right)
	}

	/// まとまりの中で1文字動かす。端にいて動けなければ `None`。
	fn inside(&self, run: &Run, offset: usize, to_right: bool) -> Option<Moved> {
		let is_forward = to_right != run.is_rtl();
		let passed = if is_forward {
			let rest = &self.text[offset.max(run.range.start)..run.range.end];
			let next = rest.graphemes(true).next()?;

			offset..offset + next.len()
		} else {
			let read = &self.text[run.range.start..offset.min(run.range.end)];
			let previous = read.graphemes(true).next_back()?;

			offset - previous.len()..offset
		};
		let to = if is_forward { passed.end } else { passed.start };

		Some(Moved {
			to: TextPosition {
				offset: to,
				// 向きの変わる境目では、今のまとまりの側に留まる。
				line_end: is_forward && to == run.range.end,
			},
			passed: Some(passed),
		})
	}

	/// 行の端から隣の行へ動かす。
	fn across_lines(&self, from: TextPosition, index: usize, to_right: bool) -> Option<Moved> {
		let is_forward = to_right != self.lines[index].is_rtl();
		let next = if is_forward {
			index + 1
		} else {
			index.checked_sub(1)?
		};

		if next >= self.lines.len() {
			return None;
		}

		let to = if is_forward {
			self.start_of_line(next)
		} else {
			self.end_of_line(next)
		};

		// 折り返した所では、行の端と隣の行の端が同じ位置なので、もう1文字動かす。
		if to.offset == from.offset {
			return self.by_character(to, to_right);
		}

		Some(Moved { to, passed: None })
	}

	/// 単語の端まで動かす。空白や改行は越える。
	fn by_word(&self, from: TextPosition, to_right: bool) -> TextPosition {
		let words: Vec<Range<usize>> = (self.text.split_word_bound_indices())
			.filter(|(_, word)| !word.trim().is_empty())
			.map(|(start, word)| start..start + word.len())
			.collect();
		let mut position = from;

		while let Some(moved) = self.by_character(position, to_right) {
			position = moved.to;

			let Some(passed) = moved.passed else {
				continue;
			};
			let index = words.partition_point(|word| word.end <= passed.start);
			let is_edge = |word: &Range<usize>| {
				let edge = if position.offset == passed.end {
					word.end
				} else {
					word.start
				};

				word.start <= passed.start && position.offset == edge
			};

			if words.get(index).is_some_and(is_edge) {
				break;
			}
		}

		position
	}
}

/// 見た目で隣にあるまとまりを返す。
fn neighbor(line: &Line, current: usize, to_right: bool) -> Option<&Run> {
	let x = line.runs[current].x;
	let others = (line.runs.iter().enumerate())
		.filter(|(index, run)| *index != current && !run.range.is_empty())
		.map(|(_, run)| run);

	if to_right {
		(others.filter(|run| run.x > x)).min_by(|left, right| left.x.total_cmp(&right.x))
	} else {
		(others.filter(|run| run.x < x)).max_by(|left, right| left.x.total_cmp(&right.x))
	}
}
