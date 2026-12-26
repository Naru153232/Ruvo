//! 文字の計測と配置。フォントの探し方と字形の作り方はプラットフォームごとに違う。

use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use crate::{Color, Command, Point, Rect, Size};

/// 段落を行に分けて配置する。
pub trait TextSystem {
	/// 段落を配置する。`max_width` がなければ、改行文字だけで行を分ける。
	/// 0を渡したときは、できるだけ細かく改行した幅になる。
	fn layout(&mut self, paragraph: &Paragraph, max_width: Option<f32>) -> Rc<dyn TextLayout>;

	/// アプリやホストが用意したフォントを加え、含まれていた書体の名前を返す。
	/// 名前が一致しない文字を表示する候補にもなる。
	fn register_font(&mut self, bytes: Vec<u8>) -> Result<Vec<String>, String>;

	/// 素材の書体を登録する。番号は Engine が内容ごとに割り振り、0 はホスト用に予約する。
	/// 失敗時には同じ名前で登録済みの書体を残す。
	fn register_font_asset(
		&mut self,
		_key: u32,
		bytes: Arc<Vec<u8>>,
	) -> Result<Vec<String>, String> {
		self.register_font(Arc::unwrap_or_clone(bytes))
	}

	/// 最後の利用元がなくなった素材だけを手放す。ホストが直接登録した書体は残す。
	fn release_font_assets(&mut self, _keys: &[u32]) {}

	/// 作り直せるキャッシュを捨てる。
	fn trim(&mut self) {}
}

/// 配置の結果。文字の位置は、全スパンをつないだ文字列の先頭からのUTF-8のバイト数で表す。
pub trait TextLayout {
	/// 全体の大きさを返す。
	fn size(&self) -> Size;

	/// 1行目の基線の位置を、上端からの距離で返す。
	fn baseline(&self) -> f32;

	/// `origin` を左上として描画命令を加える。
	fn draw(&self, origin: Point, commands: &mut Vec<Command>);

	/// 文字の位置にあるキャレットの矩形を返す。幅は0でよい。
	fn caret(&self, offset: usize) -> Rect;

	/// 点に最も近い文字の境界を返す。
	fn offset_at(&self, point: Point) -> usize;

	/// 折り返した位置では、指定した側の行にあるキャレットの矩形を返す。
	fn caret_at(&self, position: TextPosition) -> Rect {
		self.caret(position.offset)
	}

	/// 点に最も近い文字の境界を、どちらの行かも含めて返す。
	fn position_at(&self, point: Point) -> TextPosition {
		TextPosition {
			offset: self.offset_at(point),
			line_end: false,
		}
	}

	/// `from` から動かした先を返す。書く向きの混ざった行を扱えない実装では `None`。
	fn step(&self, _from: TextPosition, _step: TextStep) -> Option<TextPosition> {
		None
	}

	/// 範囲を覆う矩形を行ごとに返す。
	fn selection(&self, range: Range<usize>) -> Vec<Rect>;
}

/// 文字の境界の位置。折り返した所では、同じ境界が前の行の末尾と次の行の先頭の両方にある。
/// 書く向きが変わる所でも、同じ境界が離れた2か所に見える。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextPosition {
	pub offset: usize,
	/// 前の行の末尾、または前の文字の側を指すか。1か所にしか見えない境界では、どちらでも同じ。
	pub line_end: bool,
}

/// 配置の結果を使う、キャレットの動かし方。左右は見た目の向き。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextStep {
	Left,
	Right,
	WordLeft,
	WordRight,
	/// 行を読み始める側の端。右から左へ書く行では右端になる。
	LineStart,
	/// 行を読み終える側の端。
	LineEnd,
}

/// タブを揃える間隔。空白の幅の何倍かで表す(CSSの `tab-size` の初期値)。
const TAB_SIZE: f32 = 8.0;

/// 行の始まりから `position` 進んだ所にあるタブの、終わりの位置を返す。
///
/// `space` は字間を含まない空白の幅。次の区切りが空白の半分より近ければ、その次の区切りまで進む。
pub fn tab_end(position: f32, space: f32, letter_spacing: f32) -> f32 {
	let step = (space + letter_spacing) * TAB_SIZE;

	if step <= 0.0 {
		return position;
	}

	let next = ((position / step).floor() + 1.0) * step;

	if next - position < space / 2.0 {
		next + step
	} else {
		next
	}
}

/// まとめて改行する文字列。空白の扱いはEngineが済ませている。
///
/// タブは [`tab_end`] の位置まで進める。間隔は最初のスパンの書式で決める。
#[derive(Debug, Clone, PartialEq)]
pub struct Paragraph {
	pub spans: Vec<Span>,
	pub align: TextAlign,
	/// 幅に合わせて改行するか。
	pub wrap: bool,
	/// 幅に収まらない行の末尾を「…」にするか。改行しない段落だけで使う。
	pub ellipsis: bool,
	/// 表示する行数の上限。超える分は切り、`ellipsis` なら末尾を「…」にする。
	pub max_lines: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Span {
	pub text: String,
	pub style: TextStyle,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextStyle {
	/// CSSの `font-family` の値。例: `"Hiragino Sans", sans-serif`。
	pub family: Rc<str>,
	pub size: f32,
	/// 100から900。
	pub weight: u16,
	pub italic: bool,
	/// 行の高さ。`None` はフォントに任せる(CSSの `normal`)。
	pub line_height: Option<f32>,
	pub letter_spacing: f32,
	pub color: Color,
	pub underline: bool,
	pub strikethrough: bool,
}

impl Default for TextStyle {
	/// CSSの初期値にあたる書式を返す。
	fn default() -> Self {
		Self {
			family: "sans-serif".into(),
			size: 16.0,
			weight: 400,
			italic: false,
			line_height: None,
			letter_spacing: 0.0,
			color: Color::BLACK,
			underline: false,
			strikethrough: false,
		}
	}
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TextAlign {
	#[default]
	Start,
	Center,
	End,
	Justify,
}
