//! 長さ、割合、角度、時間、色を読む。

use velix_platform::{Color, Viewport};

use super::token::Tok;

/// 長さと割合の和。`calc(100% - 20px)` は `px: -20, percent: 1` になる。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Length {
	pub px: f32,
	pub percent: f32,
}

/// 単位をピクセルに直すのに必要な値。
#[derive(Debug, Clone, Copy)]
pub struct Units<'a> {
	pub font_size: f32,
	pub root_font_size: f32,
	pub viewport: &'a Viewport,
}

/// 計算の途中の値。
#[derive(Debug, Clone, Copy)]
enum Calc {
	Number(f32),
	Length(Length),
}

impl Length {
	pub const ZERO: Self = Self::px(0.0);

	/// ピクセルだけの長さを作る。
	pub const fn px(px: f32) -> Self {
		Self { px, percent: 0.0 }
	}

	/// 割合だけの長さを作る。1が100%を表す。
	pub const fn percent(percent: f32) -> Self {
		Self { px: 0.0, percent }
	}

	/// 割合の基準を与えてピクセルにする。
	pub fn resolve(self, base: f32) -> f32 {
		self.px + self.percent * base
	}

	/// 基準が決まっていないとき、割合を含む長さは `None` にする。
	pub fn resolve_maybe(self, base: Option<f32>) -> Option<f32> {
		match base {
			Some(base) => Some(self.resolve(base)),
			None if self.percent == 0.0 => Some(self.px),
			None => None,
		}
	}
}

impl Units<'_> {
	/// 長さか割合を読む。単位のない数は0だけを認める。
	pub fn length(&self, token: &Tok) -> Option<Length> {
		match token {
			Tok::Number(value) if *value == 0.0 => Some(Length::ZERO),
			_ => match self.calc(token)? {
				Calc::Length(length) => Some(length),
				Calc::Number(_) => None,
			},
		}
	}

	/// 割合を含まない長さを読む。
	pub fn pixels(&self, token: &Tok) -> Option<f32> {
		let length = self.length(token)?;

		(length.percent == 0.0).then_some(length.px)
	}

	/// 単位のない数を読む。
	pub fn number(&self, token: &Tok) -> Option<f32> {
		match self.calc(token)? {
			Calc::Number(value) => Some(value),
			Calc::Length(_) => None,
		}
	}

	/// 1つの字句を計算の値にする。
	fn calc(&self, token: &Tok) -> Option<Calc> {
		match token {
			Tok::Number(value) => Some(Calc::Number(*value)),
			Tok::Percent(value) => Some(Calc::Length(Length::percent(*value))),
			Tok::Dim(value, unit) => Some(Calc::Length(Length::px(value * self.unit(unit)?))),
			Tok::Func(name, args) => match &**name {
				"calc" | "" => self.sum(args),
				"min" => self.pick(args, f32::min),
				"max" => self.pick(args, f32::max),
				"clamp" => self.clamp(args),
				"env" => self.env(args),
				_ => None,
			},
			_ => None,
		}
	}

	/// 単位1つ分のピクセル数を返す。
	fn unit(&self, unit: &str) -> Option<f32> {
		let Viewport { width, height, .. } = *self.viewport;

		Some(match unit {
			"px" => 1.0,
			"em" => self.font_size,
			"rem" => self.root_font_size,
			"vw" | "dvw" | "svw" | "lvw" => width / 100.0,
			"vh" | "dvh" | "svh" | "lvh" => height / 100.0,
			"vmin" => width.min(height) / 100.0,
			"vmax" => width.max(height) / 100.0,
			"pt" => 4.0 / 3.0,
			_ => return None,
		})
	}

	/// 足し算と引き算を読む。
	fn sum(&self, tokens: &[Tok]) -> Option<Calc> {
		let mut start = 0;
		let mut sign = 1.0;
		let mut total: Option<Calc> = None;

		for index in 0..=tokens.len() {
			let next_sign = match tokens.get(index) {
				Some(Tok::Delim('+')) => 1.0,
				Some(Tok::Delim('-')) => -1.0,
				None => 1.0,
				_ => continue,
			};
			let term = self.product(&tokens[start..index])?.scale(sign);

			total = Some(match total {
				None => term,
				Some(total) => total.add(term)?,
			});
			sign = next_sign;
			start = index + 1;
		}

		total
	}

	/// 掛け算と割り算を読む。
	fn product(&self, tokens: &[Tok]) -> Option<Calc> {
		let (first, rest) = tokens.split_first()?;
		let mut total = self.calc(first)?;

		for pair in rest.chunks(2) {
			let [operator, operand] = pair else {
				return None;
			};
			let operand = self.calc(operand)?;

			total = match (operator, total, operand) {
				(Tok::Delim('*'), total, Calc::Number(n)) => total.scale(n),
				(Tok::Delim('*'), Calc::Number(n), length) => length.scale(n),
				(Tok::Delim('/'), total, Calc::Number(n)) if n != 0.0 => total.scale(1.0 / n),
				_ => return None,
			};
		}

		Some(total)
	}

	/// `min()` と `max()` を読む。割合と長さが混ざると比べられないので無効になる。
	fn pick(&self, args: &[Tok], choose: fn(f32, f32) -> f32) -> Option<Calc> {
		args.split(|token| *token == Tok::Comma)
			.map(|arg| self.sum(arg))
			.reduce(|a, b| a?.choose(b?, choose))?
	}

	/// `clamp(最小, 推奨, 最大)` を読む。
	fn clamp(&self, args: &[Tok]) -> Option<Calc> {
		let parts: Vec<Calc> = args
			.split(|token| *token == Tok::Comma)
			.map(|arg| self.sum(arg))
			.collect::<Option<_>>()?;
		let [min, value, max] = parts[..] else {
			return None;
		};

		value.choose(max, f32::min)?.choose(min, f32::max)
	}

	/// `env(safe-area-inset-top, 代わりの値)` を読む。
	fn env(&self, args: &[Tok]) -> Option<Calc> {
		let area = &self.viewport.safe_area;
		let px = match args.first()?.ident()? {
			"safe-area-inset-top" => area.top,
			"safe-area-inset-right" => area.right,
			"safe-area-inset-bottom" => area.bottom,
			"safe-area-inset-left" => area.left,
			"keyboard-inset-height" => self.viewport.keyboard_height,
			_ => return self.sum(args.get(2..)?),
		};

		Some(Calc::Length(Length::px(px)))
	}
}

impl Calc {
	/// 定数倍する。
	fn scale(self, by: f32) -> Self {
		match self {
			Self::Number(n) => Self::Number(n * by),
			Self::Length(length) => Self::Length(Length {
				px: length.px * by,
				percent: length.percent * by,
			}),
		}
	}

	/// 同じ種類どうしを足す。
	fn add(self, other: Self) -> Option<Self> {
		match (self, other) {
			(Self::Number(a), Self::Number(b)) => Some(Self::Number(a + b)),
			(Self::Length(a), Self::Length(b)) => Some(Self::Length(Length {
				px: a.px + b.px,
				percent: a.percent + b.percent,
			})),
			_ => None,
		}
	}

	/// 2つのうち片方を選ぶ。
	fn choose(self, other: Self, choose: fn(f32, f32) -> f32) -> Option<Self> {
		match (self, other) {
			(Self::Number(a), Self::Number(b)) => Some(Self::Number(choose(a, b))),
			(Self::Length(a), Self::Length(b)) if a.percent == 0.0 && b.percent == 0.0 => {
				Some(Self::Length(Length::px(choose(a.px, b.px))))
			}
			(Self::Length(a), Self::Length(b)) if a.px == 0.0 && b.px == 0.0 => {
				Some(Self::Length(Length::percent(choose(a.percent, b.percent))))
			}
			_ => None,
		}
	}
}

/// 角度をラジアンで読む。
pub fn angle(token: &Tok) -> Option<f32> {
	match token {
		Tok::Number(value) if *value == 0.0 => Some(0.0),
		Tok::Dim(value, unit) => Some(match &**unit {
			"deg" => value.to_radians(),
			"rad" => *value,
			"turn" => value * std::f32::consts::TAU,
			"grad" => (value * 0.9).to_radians(),
			_ => return None,
		}),
		_ => None,
	}
}

/// 時間をミリ秒で読む。
pub fn time(token: &Tok) -> Option<f32> {
	match token {
		Tok::Dim(value, unit) => match &**unit {
			"ms" => Some(*value),
			"s" => Some(value * 1000.0),
			_ => None,
		},
		_ => None,
	}
}

/// 色を読む。`current` は `currentColor` が指す色。
pub fn color(token: &Tok, current: Color) -> Option<Color> {
	match token {
		Tok::Hash(hex) => {
			let (r, g, b, a) = cssparser::color::parse_hash_color(hex.as_bytes()).ok()?;

			Some(Color {
				a,
				..Color::from_rgba8(r, g, b, 255)
			})
		}
		Tok::Ident(name) if name.eq_ignore_ascii_case("transparent") => Some(Color::TRANSPARENT),
		Tok::Ident(name) if name.eq_ignore_ascii_case("currentcolor") => Some(current),
		Tok::Ident(name) => {
			let (r, g, b) = cssparser::color::parse_named_color(name).ok()?;

			Some(Color::from_rgba8(r, g, b, 255))
		}
		Tok::Func(name, args) => color_function(name, args),
		_ => None,
	}
}

/// `rgb()` と `hsl()` を、コンマ区切りと空白区切りの両方の書き方で読む。
fn color_function(name: &str, args: &[Tok]) -> Option<Color> {
	let parts: Vec<&Tok> = args
		.iter()
		.filter(|token| !matches!(token, Tok::Comma | Tok::Delim('/')))
		.collect();
	let (a, b, c, alpha) = match parts[..] {
		[a, b, c] => (a, b, c, 1.0),
		[a, b, c, alpha] => (a, b, c, unit_value(alpha, 1.0)?),
		_ => return None,
	};

	match name {
		"rgb" | "rgba" => Some(Color::rgba(
			unit_value(a, 255.0)?,
			unit_value(b, 255.0)?,
			unit_value(c, 255.0)?,
			alpha,
		)),
		"hsl" | "hsla" => {
			let hue = match a {
				Tok::Number(degrees) => *degrees,
				other => angle(other)?.to_degrees(),
			};
			let [r, g, b] = hsl_to_rgb(hue, unit_value(b, 100.0)?, unit_value(c, 100.0)?);

			Some(Color::rgba(r, g, b, alpha))
		}
		_ => None,
	}
}

/// 割合、または `full` を1とする数を、0から1の値にする。
fn unit_value(token: &Tok, full: f32) -> Option<f32> {
	let value = match token {
		Tok::Percent(value) => *value,
		Tok::Number(value) => value / full,
		_ => return None,
	};

	Some(value.clamp(0.0, 1.0))
}

/// 色相(度)、彩度、明度からRGBを求める。
fn hsl_to_rgb(hue: f32, saturation: f32, lightness: f32) -> [f32; 3] {
	let amount = saturation * lightness.min(1.0 - lightness);

	[0.0, 8.0, 4.0].map(|n| {
		let k = (n + hue / 30.0).rem_euclid(12.0);

		lightness - amount * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
	})
}

#[cfg(test)]
mod tests {
	use super::super::token::tokenize;
	use super::*;

	/// 1つの長さを読む。文字は10px、ルートは16px、画面は200x100とする。
	fn length(text: &str) -> Option<Length> {
		let viewport = Viewport {
			keyboard_height: 30.0,
			..Viewport::new(200.0, 100.0, 1.0)
		};
		let units = Units {
			font_size: 10.0,
			root_font_size: 16.0,
			viewport: &viewport,
		};

		units.length(&tokenize(text)?[0])
	}

	/// 各単位がピクセルになることを確認する。
	#[test]
	fn units_become_pixels() {
		for (text, px) in [
			("5px", 5.0),
			("2em", 20.0),
			("2rem", 32.0),
			("10vw", 20.0),
			("10vh", 10.0),
			("10vmin", 10.0),
			("10vmax", 20.0),
			("0", 0.0),
			("env(keyboard-inset-height)", 30.0),
			("env(unknown, 7px)", 7.0),
		] {
			assert_eq!(length(text), Some(Length::px(px)), "{text}");
		}

		assert_eq!(length("5"), None);
		assert_eq!(length("5foo"), None);
	}

	/// 計算式と、比べられない式の扱いを確認する。
	#[test]
	fn math_functions_are_evaluated() {
		let mixed = Length {
			px: -20.0,
			percent: 1.0,
		};

		assert_eq!(length("calc(100% - 2 * 10px)"), Some(mixed));
		assert_eq!(length("calc((1px + 2px) * 3 / 2)"), Some(Length::px(4.5)));
		assert_eq!(length("min(5px, 3px, 4px)"), Some(Length::px(3.0)));
		assert_eq!(length("clamp(10px, 50vw, 60px)"), Some(Length::px(60.0)));
		assert_eq!(length("max(10%, 3px)"), None);
		assert_eq!(length("calc(1px / 0)"), None);
		assert_eq!(length("calc(1px + 2)"), None);
	}

	/// 色の書き方ごとの結果を確認する。
	#[test]
	fn colors_are_read() {
		for (text, rgba) in [
			("#2563eb", [37, 99, 235, 255]),
			("#fff8", [255, 255, 255, 136]),
			("white", [255, 255, 255, 255]),
			("rgb(255, 0, 0)", [255, 0, 0, 255]),
			("rgb(0 255 0 / 50%)", [0, 255, 0, 128]),
			("hsl(240, 100%, 50%)", [0, 0, 255, 255]),
			("transparent", [0, 0, 0, 0]),
		] {
			let color = color(&tokenize(text).unwrap()[0], Color::BLACK);

			assert_eq!(color.map(Color::to_rgba8), Some(rgba), "{text}");
		}

		assert_eq!(color(&tokenize("nocolor").unwrap()[0], Color::BLACK), None);
	}
}
