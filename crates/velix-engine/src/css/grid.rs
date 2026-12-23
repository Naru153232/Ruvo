//! Gridの計算済みの値。

use super::value::Length;

/// 1つの方向に作る列や行、線の番号の上限。壊れた値でメモリを使い切らないようにする。
pub const MAX_TRACKS: usize = 1000;

/// 列か行の大きさの、片方の端。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Breadth {
	Fixed(Length),
	MinContent,
	MaxContent,
	Auto,
	/// 余りを分ける比(`fr`)。最大の側にだけ現れる。
	Flex(f32),
}

/// 1つの列か行の大きさの範囲。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackSize {
	pub min: Breadth,
	pub max: Breadth,
	/// `fit-content()` の上限。
	pub limit: Option<Length>,
}

/// `grid-template-columns` か `grid-template-rows`。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TrackList {
	pub tracks: Vec<TrackSize>,
	pub repeat: Option<AutoRepeat>,
}

/// 入るだけ繰り返す列か行。
#[derive(Debug, Clone, PartialEq)]
pub struct AutoRepeat {
	/// `TrackList::tracks` の中の、挿入する位置。
	pub at: usize,
	pub tracks: Vec<TrackSize>,
	/// 子のない列や行を消す(`auto-fit`)か。
	pub fit: bool,
}

/// Gridにする要素の指定。
#[derive(Debug, Clone, PartialEq)]
pub struct GridStyle {
	pub columns: TrackList,
	pub rows: TrackList,
	/// 足りないときに増やす列と行。空にはならない。
	pub auto_columns: Vec<TrackSize>,
	pub auto_rows: Vec<TrackSize>,
	/// 縦に並べてから次の列に進むか。
	pub column_flow: bool,
	/// 前の空きを埋めるか。
	pub dense: bool,
}

/// 子を置く範囲の、片方の端。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GridLine {
	#[default]
	Auto,
	/// 1から数える線の番号。負の番号は終わりから数える。
	Line(i32),
	Span(u16),
}

impl TrackSize {
	pub const AUTO: Self = Self::same(Breadth::Auto);

	/// 最小と最大が同じ範囲を作る。
	pub const fn same(size: Breadth) -> Self {
		Self {
			min: size,
			max: size,
			limit: None,
		}
	}

	/// 中身を見なくても大きさの目安が決まるかを返す。
	pub fn is_fixed(&self) -> bool {
		matches!(self.min, Breadth::Fixed(_)) || matches!(self.max, Breadth::Fixed(_))
	}
}

impl Default for GridStyle {
	/// 列も行も指定しないGridを返す。
	fn default() -> Self {
		Self {
			columns: TrackList::default(),
			rows: TrackList::default(),
			auto_columns: vec![TrackSize::AUTO],
			auto_rows: vec![TrackSize::AUTO],
			column_flow: false,
			dense: false,
		}
	}
}
