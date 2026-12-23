//! Gridの子を置く列と行を決める。大きさは扱わない。

use std::collections::HashMap;

use crate::css::grid::GridLine;

/// 1つの方向で占める範囲。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Span {
	pub start: usize,
	pub len: usize,
}

/// 子ごとの範囲と、必要な列と行の数。どの組も、列、行の順に並べる。
pub struct Placement {
	pub areas: Vec<[Span; 2]>,
	pub counts: [usize; 2],
	/// 指定された範囲より前に増えた数。
	pub before: [usize; 2],
}

/// 空きを探すときの進み方。
#[derive(Clone, Copy)]
pub struct Flow {
	/// 縦に並べてから次の列に進むか。
	pub column: bool,
	/// 毎回、最初の空きから探すか。
	pub dense: bool,
}

/// 線の番号を解いた範囲。`start` は、指定された範囲の最初の線を0とする。
#[derive(Clone, Copy)]
struct Request {
	start: Option<i32>,
	len: usize,
}

/// 使用済みのます。`major` は、並べ終わったときに進む方向の番号。
struct Occupancy {
	/// 並べる方向のますの数。
	width: usize,
	lines: Vec<Vec<bool>>,
	/// これより前は、すべて埋まっている。
	full: usize,
}

impl Span {
	/// 次の番号を返す。
	pub fn end(self) -> usize {
		self.start + self.len
	}
}

impl Request {
	/// 始まりと終わりの線から範囲を作る。`explicit` は指定された列や行の数。
	fn new(lines: [GridLine; 2], explicit: usize) -> Self {
		let index = |line: i32| match line > 0 {
			true => line - 1,
			false => explicit as i32 + 1 + line,
		};
		let (start, len) = match lines {
			[GridLine::Line(a), GridLine::Line(b)] => {
				let (a, b) = (index(a), index(b));
				(Some(a.min(b)), a.abs_diff(b).max(1) as usize)
			}
			[GridLine::Line(a), GridLine::Span(len)] => (Some(index(a)), len.into()),
			[GridLine::Line(a), GridLine::Auto] => (Some(index(a)), 1),
			[GridLine::Span(len), GridLine::Line(b)] => {
				(Some(index(b) - i32::from(len)), len.into())
			}
			[GridLine::Auto, GridLine::Line(b)] => (Some(index(b) - 1), 1),
			[GridLine::Span(len), _] | [GridLine::Auto, GridLine::Span(len)] => (None, len.into()),
			[GridLine::Auto, GridLine::Auto] => (None, 1),
		};
		Self { start, len }
	}

	/// 前に増えた数だけずらした、始まりの番号を返す。
	fn shifted(self, before: usize) -> Option<usize> {
		self.start.map(|start| (start + before as i32) as usize)
	}
}

impl Occupancy {
	/// 範囲がすべて空いているかを返す。まだないますは、空いているとみなす。
	fn is_free(&self, major: Span, minor: Span) -> bool {
		(self.lines.iter().take(major.end()).skip(major.start)).all(|line| {
			!line
				.iter()
				.take(minor.end())
				.skip(minor.start)
				.any(|used| *used)
		})
	}

	/// 並べる方向のますを、少なくとも `width` まで増やす。
	fn widen(&mut self, width: usize) {
		if width <= self.width {
			return;
		}

		self.width = width;
		self.full = 0;

		for line in &mut self.lines {
			line.resize(width, false);
		}
	}

	/// 範囲を使用済みにする。
	fn fill(&mut self, major: Span, minor: Span) {
		if self.lines.len() < major.end() {
			self.lines.resize(major.end(), vec![false; self.width]);
		}

		for line in &mut self.lines[major.start..major.end()] {
			line[minor.start..minor.end()].fill(true);
		}

		while (self.lines.get(self.full)).is_some_and(|line| !line.contains(&false)) {
			self.full += 1;
		}
	}
}

/// 子を1つずつ空いているますに置く。
struct Placer {
	occupied: Occupancy,
	/// 子の順に並べた、`[列, 行]` の範囲。
	areas: Vec<[Span; 2]>,
	/// 並べる方向と、次へ進む方向の番号。0が横、1が縦。
	minor: usize,
	major: usize,
	before: [usize; 2],
	dense: bool,
}

impl Placer {
	/// 位置の決まっている範囲を、前に増えた分だけずらして返す。
	fn fixed(&self, request: &[Request; 2], axis: usize) -> Option<Span> {
		let start = request[axis].shifted(self.before[axis])?;
		let len = request[axis].len;

		Some(Span { start, len })
	}

	/// 子を置き、ますを使用済みにする。
	fn settle(&mut self, index: usize, major: Span, minor: Span) {
		self.occupied.fill(major, minor);
		self.areas[index][self.major] = major;
		self.areas[index][self.minor] = minor;
	}

	/// 両方の位置が決まっている子を置く。
	fn place_fixed(&mut self, requests: &[[Request; 2]]) {
		for (index, request) in requests.iter().enumerate() {
			let major = self.fixed(request, self.major);
			let minor = self.fixed(request, self.minor);

			if let (Some(major), Some(minor)) = (major, minor) {
				self.settle(index, major, minor);
			}
		}
	}

	/// 進む方向の位置だけが決まっている子を、その中の空きに置く。
	fn place_locked(&mut self, requests: &[[Request; 2]]) {
		let mut next_in_line = HashMap::new();

		for (index, request) in requests.iter().enumerate() {
			let major = self.fixed(request, self.major);
			let (Some(major), None) = (major, request[self.minor].start) else {
				continue;
			};
			let len = request[self.minor].len;
			let next = next_in_line.entry(major.start).or_insert(0);
			let mut start = if self.dense { 0 } else { *next };

			while !self.occupied.is_free(major, Span { start, len }) {
				start += 1;
			}

			*next = start + len;
			// 指定された範囲に空きがなければ、並べる方向を広げる。
			self.occupied.widen(start + len);
			self.settle(index, major, Span { start, len });
		}
	}

	/// 残りの子を、前に置いた子の続きから順に置く。
	fn place_flowing(&mut self, requests: &[[Request; 2]]) {
		let (mut line, mut column) = (0, 0);

		for (index, request) in requests.iter().enumerate() {
			if request[self.major].start.is_some() {
				continue;
			}

			let known = request[self.minor].shifted(self.before[self.minor]);

			if self.dense {
				(line, column) = (self.occupied.full, 0);
			}

			if let Some(start) = known {
				line += usize::from(start < column);
				column = start;
			}

			let (depth, len) = (request[self.major].len, request[self.minor].len);

			loop {
				let major = Span {
					start: line,
					len: depth,
				};
				let minor = Span { start: column, len };

				if minor.end() <= self.occupied.width && self.occupied.is_free(major, minor) {
					self.settle(index, major, minor);
					break;
				}

				if known.is_none() && minor.end() < self.occupied.width {
					column += 1;
				} else {
					(line, column) = (line + 1, known.unwrap_or(0));
				}
			}
		}
	}
}

/// 子の `[列, 行]` の線から、置く範囲を決める。並びは子の順のまま返す。
pub fn place_items(items: &[[[GridLine; 2]; 2]], explicit: [usize; 2], flow: Flow) -> Placement {
	let (minor, major) = (usize::from(flow.column), usize::from(!flow.column));
	let requests: Vec<[Request; 2]> = (items.iter())
		.map(|lines| [0, 1].map(|axis| Request::new(lines[axis], explicit[axis])))
		.collect();
	let before = [0, 1].map(|axis| {
		let first = requests.iter().filter_map(|request| request[axis].start);
		first.min().map_or(0, |first| (-first).max(0) as usize)
	});

	// 並べる方向の数は、指定された範囲と、位置か長さの決まった子がすべて入る大きさにする。
	let ends = requests.iter().map(|request| {
		let start = request[minor].shifted(before[minor]).unwrap_or(0);
		start + request[minor].len
	});
	let width = ends.max().unwrap_or(0).max(before[minor] + explicit[minor]);
	let mut placer = Placer {
		occupied: Occupancy {
			width,
			lines: Vec::new(),
			full: 0,
		},
		areas: vec![[Span::default(); 2]; items.len()],
		minor,
		major,
		before,
		dense: flow.dense,
	};

	placer.place_fixed(&requests);
	placer.place_locked(&requests);
	placer.place_flowing(&requests);

	let mut counts = [0; 2];
	counts[minor] = placer.occupied.width;
	counts[major] = (placer.occupied.lines.len()).max(before[major] + explicit[major]);

	Placement {
		areas: placer.areas,
		counts,
		before,
	}
}
