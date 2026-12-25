//! `oklch()` など、sRGB以外の座標で書いた色をsRGBに直す。
//!
//! sRGBで表せない鮮やかな色は、成分ごとに範囲の端へ寄せる。

use velix_platform::Color;

use super::token::Tok;
use super::value::angle;

/// 100%にあたる `lab()` の `a` と `b`、`lch()` の鮮やかさ。
const LAB_AXIS: f32 = 125.0;
const LCH_CHROMA: f32 = 150.0;
/// 100%にあたる `oklab()` の `a` と `b`、`oklch()` の鮮やかさ。
const OK_AXIS: f32 = 0.4;

/// `lab()`、`lch()`、`oklab()`、`oklch()`、`hwb()` を読む。区切りは空白だけを使える。
pub(super) fn color(name: &str, args: &[Tok]) -> Option<Color> {
	let ([a, b, c], alpha) = match args {
		[a, b, c] => ([a, b, c], 1.0),
		[a, b, c, Tok::Delim('/'), alpha] => ([a, b, c], amount(alpha, 1.0)?.clamp(0.0, 1.0)),
		_ => return None,
	};
	let [red, green, blue] = match name {
		"oklab" => oklab(lightness(a, 1.0)?, amount(b, OK_AXIS)?, amount(c, OK_AXIS)?),
		"oklch" => {
			let (x, y) = polar(amount(b, OK_AXIS)?, hue(c)?);

			oklab(lightness(a, 1.0)?, x, y)
		}
		"lab" => lab(
			lightness(a, 100.0)?,
			amount(b, LAB_AXIS)?,
			amount(c, LAB_AXIS)?,
		),
		"lch" => {
			let (x, y) = polar(amount(b, LCH_CHROMA)?, hue(c)?);

			lab(lightness(a, 100.0)?, x, y)
		}
		"hwb" => hwb(hue(a)?, amount(b, 100.0)?, amount(c, 100.0)?),
		_ => return None,
	};
	let in_range = |value: f32| value.clamp(0.0, 1.0);

	Some(Color::rgba(
		in_range(red),
		in_range(green),
		in_range(blue),
		alpha,
	))
}

/// 数か、`full` を100%とする割合を読む。`none` は0とみなす。
fn amount(token: &Tok, full: f32) -> Option<f32> {
	let value = match token {
		Tok::Number(value) => *value,
		Tok::Percent(value) => value * full,
		token if token.is("none") => 0.0,
		_ => return None,
	};

	value.is_finite().then_some(value)
}

/// 明るさを、範囲の中の値として読む。
fn lightness(token: &Tok, full: f32) -> Option<f32> {
	amount(token, full).map(|value| value.clamp(0.0, full))
}

/// 色相を度で読む。
fn hue(token: &Tok) -> Option<f32> {
	match token {
		Tok::Number(_) => amount(token, 1.0),
		token if token.is("none") => Some(0.0),
		token => angle(token).map(f32::to_degrees),
	}
}

/// 鮮やかさと色相を、2つの軸の値に直す。
fn polar(chroma: f32, hue: f32) -> (f32, f32) {
	let (sin, cos) = hue.to_radians().sin_cos();
	let chroma = chroma.max(0.0);

	(chroma * cos, chroma * sin)
}

/// OklabをsRGBに直す。係数はOklabの定義による。
fn oklab(lightness: f32, a: f32, b: f32) -> [f32; 3] {
	let long = (lightness + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
	let medium = (lightness - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
	let short = (lightness - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);

	[
		4.076_741_7 * long - 3.307_711_6 * medium + 0.230_969_94 * short,
		-1.268_438 * long + 2.609_757_4 * medium - 0.341_319_4 * short,
		-0.004_196_086_3 * long - 0.703_418_6 * medium + 1.707_614_7 * short,
	]
	.map(encode)
}

/// CIE Lab(白の基準はD50)をsRGBに直す。
fn lab(lightness: f32, a: f32, b: f32) -> [f32; 3] {
	/// D50の白のXとZ。
	const WHITE: [f32; 2] = [0.964_295_7, 0.825_104_6];
	const EPSILON: f32 = 216.0 / 24389.0;
	const KAPPA: f32 = 24389.0 / 27.0;

	let middle = (lightness + 16.0) / 116.0;
	let curve = |value: f32| match value.powi(3) > EPSILON {
		true => value.powi(3),
		false => (116.0 * value - 16.0) / KAPPA,
	};
	let x = curve(middle + a / 500.0) * WHITE[0];
	let y = curve(middle);
	let z = curve(middle - b / 200.0) * WHITE[1];

	[
		3.134_136 * x - 1.617_386 * y - 0.490_662 * z,
		-0.978_795 * x + 1.916_254 * y + 0.033_443 * z,
		0.071_955 * x - 0.228_977 * y + 1.405_386 * z,
	]
	.map(encode)
}

/// 色相に、白と黒を混ぜる。
fn hwb(hue: f32, white: f32, black: f32) -> [f32; 3] {
	let (white, black) = (white.max(0.0) / 100.0, black.max(0.0) / 100.0);

	if white + black >= 1.0 {
		return [white / (white + black); 3];
	}

	// 色相の円を、赤、緑、青の山に分ける。
	[0.0, 8.0, 4.0].map(|offset| {
		let at = (offset + hue / 30.0).rem_euclid(12.0);
		let pure = 0.5 - 0.5 * (at - 3.0).min(9.0 - at).clamp(-1.0, 1.0);

		pure * (1.0 - white - black) + white
	})
}

/// 光の強さに比例する値を、sRGBの値に直す。
fn encode(value: f32) -> f32 {
	match value <= 0.003_130_8 {
		true => value * 12.92,
		false => 1.055 * value.powf(1.0 / 2.4) - 0.055,
	}
}
