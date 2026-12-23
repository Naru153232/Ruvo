//! 1つの宣言を計算済みのスタイルに反映する入口と、共通の読み取り処理。

use velix_platform::Color;

use super::style::Style;
use super::token::Tok;
use super::value::{Length, Units};
use super::{apply_box, apply_grid, apply_motion, apply_paint, apply_text};

/// 宣言を反映した結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Applied {
	Yes,
	/// プロパティは知っているが、値が読めない。
	InvalidValue,
	UnknownProperty,
}

/// 値を読むときの前提。
pub struct Context<'a> {
	pub units: Units<'a>,
	pub parent: &'a Style,
}

impl From<Option<()>> for Applied {
	/// 値を読めたかどうかを結果にする。
	fn from(done: Option<()>) -> Self {
		match done {
			Some(()) => Self::Yes,
			None => Self::InvalidValue,
		}
	}
}

/// 展開済みの値を `style` に反映する。読めない値なら `style` を変えない。
pub fn apply(style: &mut Style, name: &str, value: &[Tok], cx: &Context<'_>) -> Applied {
	if let [Tok::Ident(keyword)] = value {
		let source = match &**keyword {
			"inherit" => Some(cx.parent.clone()),
			"initial" => Some(Style::default()),
			"unset" => Some(Style::inherit(cx.parent)),
			_ => None,
		};
		if let Some(source) = source {
			return copy_property(style, name, &source);
		}
	}
	let mut next = style.clone();
	let result = apply_box::apply(&mut next, name, value, cx)
		.or_else(|| apply_grid::apply(&mut next, name, value, cx))
		.or_else(|| apply_text::apply(&mut next, name, value, cx))
		.or_else(|| apply_paint::apply(&mut next, name, value, cx))
		.or_else(|| apply_motion::apply(&mut next, name, value))
		.unwrap_or(Applied::UnknownProperty);
	if result == Applied::Yes {
		*style = next;
	}
	result
}

/// `inherit` などのために、1つのプロパティを別のスタイルから写す。
fn copy_property(style: &mut Style, name: &str, from: &Style) -> Applied {
	let (font, source) = (&mut style.text.font, &from.text.font);
	match name {
		"color" => font.color = source.color,
		"font-family" => font.family = source.family.clone(),
		"font-size" => font.size = source.size,
		"font-weight" => font.weight = source.weight,
		"font-style" => font.italic = source.italic,
		"letter-spacing" => font.letter_spacing = source.letter_spacing,
		"line-height" => {
			font.line_height = source.line_height;
			style.text.line_height_factor = from.text.line_height_factor;
		}
		"text-align" => style.text.align = from.text.align,
		"white-space" => style.text.white_space = from.text.white_space,
		"cursor" => style.text.cursor = from.text.cursor,
		"user-select" => style.text.no_select = from.text.no_select,
		"visibility" => style.text.hidden = from.text.hidden,
		"background" | "background-color" => style.paint.background = from.paint.background,
		"border-radius" => style.paint.radius = from.paint.radius,
		"opacity" => style.paint.opacity = from.paint.opacity,
		"width" => style.layout.width = from.layout.width,
		"height" => style.layout.height = from.layout.height,
		"display" => style.layout.display = from.layout.display,
		_ => return Applied::InvalidValue,
	}
	Applied::Yes
}

/// 1つだけの字句を返す。
pub(super) fn single(value: &[Tok]) -> Option<&Tok> {
	match value {
		[token] => Some(token),
		_ => None,
	}
}

/// 1つだけの識別子を、一覧の対応する値にする。
pub(super) fn keyword<T: Copy>(value: &[Tok], table: &[(&str, T)]) -> Option<T> {
	let token = single(value)?;
	table
		.iter()
		.find(|(name, _)| token.is(name))
		.map(|(_, result)| *result)
}

/// 1つから4つの値を、上、右、下、左の4つに広げる。
pub(super) fn four<T: Copy>(
	value: &[Tok],
	mut read: impl FnMut(&Tok) -> Option<T>,
) -> Option<[T; 4]> {
	let parts: Vec<T> = value.iter().map(&mut read).collect::<Option<_>>()?;
	Some(match parts[..] {
		[all] => [all; 4],
		[vertical, horizontal] => [vertical, horizontal, vertical, horizontal],
		[top, horizontal, bottom] => [top, horizontal, bottom, horizontal],
		[top, right, bottom, left] => [top, right, bottom, left],
		_ => return None,
	})
}

/// `top` などの辺の名前を番号にする。
pub(super) fn side(name: &str) -> Option<usize> {
	["top", "right", "bottom", "left"]
		.iter()
		.position(|side| *side == name)
}

impl Context<'_> {
	/// `auto` を `None` として長さを読む。
	pub(super) fn auto_length(&self, token: &Tok) -> Option<Option<Length>> {
		if token.is("auto") {
			return Some(None);
		}
		self.units.length(token).map(Some)
	}

	/// 負でない長さを読む。
	pub(super) fn positive(&self, token: &Tok) -> Option<Length> {
		self.units
			.length(token)
			.filter(|length| length.percent != 0.0 || length.px >= 0.0)
	}

	/// 枠線の幅を読む。
	pub(super) fn line_width(&self, token: &Tok) -> Option<f32> {
		match token {
			token if token.is("thin") => Some(1.0),
			token if token.is("medium") => Some(3.0),
			token if token.is("thick") => Some(5.0),
			token => self.units.pixels(token).filter(|width| *width >= 0.0),
		}
	}
}

/// 要素の文字の色を `currentColor` として色を読む。
pub(super) fn color(style: &Style, token: &Tok) -> Option<Color> {
	super::value::color(token, style.color())
}
