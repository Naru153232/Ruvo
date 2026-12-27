//! スイッチや進行状況など、OS が用意する小さな操作部品。
//!
//! 値と色はアプリが決め、Engine は位置と一緒にホストへ渡す。ホストは OS の部品を描画面の上に
//! 置き、利用者の操作を [`ControlEvent`] で返す。部品を持たないホストでは Engine が描く。

use crate::Color;

/// 操作部品の種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ControlKind {
	Switch,
	Checkbox,
	Radio,
	Slider,
	Progress,
	Spinner,
	/// 横に並べた選択肢から1つを選ぶ。
	Segments,
	/// 減らすボタンと増やすボタン。
	Stepper,
	/// 何枚目のページかを示す点。
	Pages,
}

impl ControlKind {
	/// すべての種類。
	pub const ALL: [Self; 9] = [
		Self::Switch,
		Self::Checkbox,
		Self::Radio,
		Self::Slider,
		Self::Progress,
		Self::Spinner,
		Self::Segments,
		Self::Stepper,
		Self::Pages,
	];

	/// SDK と共通の名前。
	pub fn name(self) -> &'static str {
		match self {
			Self::Switch => "switch",
			Self::Checkbox => "checkbox",
			Self::Radio => "radio",
			Self::Slider => "slider",
			Self::Progress => "progress",
			Self::Spinner => "spinner",
			Self::Segments => "segments",
			Self::Stepper => "stepper",
			Self::Pages => "pages",
		}
	}

	/// 名前から種類を探す。
	pub fn parse(name: &str) -> Option<Self> {
		Self::ALL.into_iter().find(|kind| kind.name() == name)
	}
}

/// 操作部品の今の値と見た目。
#[derive(Clone, Debug, PartialEq)]
pub struct Control {
	pub kind: ControlKind,
	/// 入り切りは 0 か 1、スライダーと進行状況は 0 から 1 の割合、選択肢とページは番号。
	/// 終わりの分からない進行状況は None。
	pub value: Option<f32>,
	/// 選択肢の文字。ページでは、枚数だけ空の文字を並べる。
	pub items: Vec<String>,
	/// 増やすと減らすのうち、押せない側。
	pub at_min: bool,
	pub at_max: bool,
	pub disabled: bool,
	/// 0 から 1。操作できないときの薄さも含む。
	pub opacity: f32,
	/// 選んでいる部分の色。None なら OS の標準の色。
	pub tint: Option<Color>,
	/// 選んでいない部分の色。
	pub track: Option<Color>,
	/// つまみの色。
	pub thumb: Option<Color>,
}

impl Control {
	/// 入っているか。
	pub fn is_on(&self) -> bool {
		self.value.unwrap_or_default() >= 0.5
	}
}

/// ホストが持つ操作部品の、標準の大きさとできること。
#[derive(Clone, Debug, PartialEq)]
pub struct ControlSupport {
	pub kind: ControlKind,
	/// 論理ピクセルの大きさ。0 の側は、アプリの指定に合わせて伸び縮みする。
	pub width: f32,
	pub height: f32,
	/// 変えられる色の名前 (`tint`、`track`、`thumb`) と、終わりの分からない進行状況を
	/// 見せられることを表す `indeterminate` のうちのいくつか。
	pub options: &'static [&'static str],
}

/// 利用者が操作部品を動かした。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ControlEvent {
	/// スライダーを動かし始めた。
	Start,
	/// 値が変わった。意味は [`Control::value`] と同じ。増減のボタンは -1 か 1。
	Change(f32),
	/// スライダーから手を離した。
	End,
}
