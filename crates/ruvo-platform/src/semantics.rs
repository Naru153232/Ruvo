//! 支援技術に見せる要素の型。意味は WAI-ARIA の同じ名前の役割と属性に合わせる。

use crate::{NodeId, Rect};

/// 支援技術に見せる要素。ホストが一覧をOSの形式に直す。
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticsNode {
	pub id: NodeId,
	pub role: Role,
	pub label: String,
	/// 入力欄の文字、または `aria-valuetext`。パスワードの欄では常に `None`。
	pub value: Option<String>,
	pub bounds: Rect,
	pub focused: bool,
	pub disabled: bool,
	/// 押すとクリックになるか。無効な要素でも変わらない。
	pub pressable: bool,
	pub state: SemanticsState,
}

/// 要素の種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
	Button,
	TextInput,
	Text,
	Image,
	Link,
	Heading,
	Checkbox,
	Radio,
	Switch,
	Tab,
	Slider,
	ProgressBar,
	/// 重ねて表示する画面。名前があるときだけ伝え、中の要素はそのまま読む。
	Dialog,
	/// タブの並び。名前があるときだけ伝え、中のタブはそのまま読む。
	TabList,
}

/// 役割に加えて伝える状態。`None` は、その状態を持たない要素を表す。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SemanticsState {
	/// チェック、スイッチ、切り替えボタンのオンとオフ。
	pub checked: Option<Checked>,
	pub selected: Option<bool>,
	pub expanded: Option<bool>,
	/// 見出しの深さ。1から始まる。
	pub level: Option<u8>,
	/// スライダーと進み具合の値。
	pub range: Option<ValueRange>,
	/// 名前の後に読み上げる補足。
	pub description: Option<String>,
	pub live: Live,
	/// 改行を入れられる入力欄か。
	pub multiline: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Checked {
	False,
	True,
	/// 一部だけが選ばれている。
	Mixed,
}

/// 値の範囲。`min <= now <= max` を満たす。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ValueRange {
	pub min: f32,
	pub max: f32,
	/// 進み具合が分からない間は `None`。
	pub now: Option<f32>,
}

/// 内容が変わったときに、フォーカスを移さずに読み上げるか。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Live {
	#[default]
	Off,
	/// いまの読み上げが終わってから伝える。
	Polite,
	/// いまの読み上げを止めて伝える。
	Assertive,
}
