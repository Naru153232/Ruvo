//! 途中の値を計算できるプロパティの一覧。

use std::rc::Rc;

use velix_platform::{Color, Transform};

use super::matrix::mix_matrix;
use crate::css::style::{Shadow, Style, TransformMix, TransformOp};
use crate::css::value::Length;

/// 途中の値を計算できる値。
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
	Number(f32),
	/// `None` は `auto` や `currentColor`。途中の値は作れない。
	Length(Option<Length>),
	Color(Option<Color>),
	Transform(Vec<TransformOp>),
	Shadows(Vec<Shadow>),
}

/// 1つのプロパティの読み書き。
pub struct Property {
	pub name: &'static str,
	pub get: fn(&Style) -> Value,
	pub set: fn(&mut Style, Value),
}

/// 値の種類ごとに、読み書きの関数を作る。
macro_rules! property {
	($name:literal, $kind:ident, $($path:tt)+) => {
		Property {
			name: $name,
			get: |style| Value::$kind(style.$($path)+.clone()),
			set: |style, value| {
				if let Value::$kind(value) = value {
					style.$($path)+ = value;
				}
			},
		}
	};
	($name:literal, some $kind:ident, $($path:tt)+) => {
		Property {
			name: $name,
			get: |style| Value::$kind(Some(style.$($path)+)),
			set: |style, value| {
				if let Value::$kind(Some(value)) = value {
					style.$($path)+ = value;
				}
			},
		}
	};
}

pub const PROPERTIES: &[Property] = &[
	property!("opacity", Number, paint.opacity),
	property!("transform", Transform, paint.transform),
	property!("translate", Transform, paint.translate),
	property!("rotate", Transform, paint.rotate),
	property!("scale", Transform, paint.scale),
	property!("background-color", some Color, paint.background),
	property!("color", some Color, text.font.color),
	property!("box-shadow", Shadows, paint.shadows),
	property!("width", Length, layout.width),
	property!("height", Length, layout.height),
	property!("min-width", Length, layout.min_width),
	property!("min-height", Length, layout.min_height),
	property!("max-width", Length, layout.max_width),
	property!("max-height", Length, layout.max_height),
	property!("flex-basis", Length, layout.basis),
	property!("flex-grow", Number, layout.grow),
	property!("flex-shrink", Number, layout.shrink),
	property!("row-gap", some Length, layout.row_gap),
	property!("column-gap", some Length, layout.column_gap),
	property!("top", Length, layout.inset[0]),
	property!("right", Length, layout.inset[1]),
	property!("bottom", Length, layout.inset[2]),
	property!("left", Length, layout.inset[3]),
	property!("margin-top", Length, layout.margin[0]),
	property!("margin-right", Length, layout.margin[1]),
	property!("margin-bottom", Length, layout.margin[2]),
	property!("margin-left", Length, layout.margin[3]),
	property!("padding-top", some Length, layout.padding[0]),
	property!("padding-right", some Length, layout.padding[1]),
	property!("padding-bottom", some Length, layout.padding[2]),
	property!("padding-left", some Length, layout.padding[3]),
	property!("border-top-width", Number, layout.border[0]),
	property!("border-right-width", Number, layout.border[1]),
	property!("border-bottom-width", Number, layout.border[2]),
	property!("border-left-width", Number, layout.border[3]),
	property!("border-top-color", Color, paint.border_color[0]),
	property!("border-right-color", Color, paint.border_color[1]),
	property!("border-bottom-color", Color, paint.border_color[2]),
	property!("border-left-color", Color, paint.border_color[3]),
	property!("border-top-left-radius", some Length, paint.radius[0]),
	property!("border-top-right-radius", some Length, paint.radius[1]),
	property!("border-bottom-right-radius", some Length, paint.radius[2]),
	property!("border-bottom-left-radius", some Length, paint.radius[3]),
	property!("transform-origin", some Length, paint.origin[0]),
	property!("transform-origin", some Length, paint.origin[1]),
	property!("font-size", Number, text.font.size),
	property!("letter-spacing", Number, text.font.letter_spacing),
];

/// `written` と書いた指定が、`property` に効くかを返す。
pub fn covers(written: &str, property: &str) -> bool {
	let part = |suffix: &str| property.starts_with("border-") && property.ends_with(suffix);

	match written {
		"all" => true,
		"inset" => matches!(property, "top" | "right" | "bottom" | "left"),
		"gap" => matches!(property, "row-gap" | "column-gap"),
		"border-color" => part("-color"),
		"border-width" => part("-width"),
		"border-radius" => part("-radius"),
		"border" => part("-color") || part("-width"),
		_ => property
			.strip_prefix(written)
			.is_some_and(|rest| rest.is_empty() || rest.starts_with('-')),
	}
}

/// 2つの数の間を返す。
fn lerp(a: f32, b: f32, t: f32) -> f32 {
	a + (b - a) * t
}

/// 2つの値の間を返す。計算できない組み合わせは `None`。
pub fn mix(a: &Value, b: &Value, t: f32) -> Option<Value> {
	Some(match (a, b) {
		(Value::Number(a), Value::Number(b)) => Value::Number(lerp(*a, *b, t)),
		(Value::Length(Some(a)), Value::Length(Some(b))) => {
			Value::Length(Some(mix_length(*a, *b, t)))
		}
		(Value::Color(Some(a)), Value::Color(Some(b))) => Value::Color(Some(mix_color(*a, *b, t))),
		(Value::Transform(a), Value::Transform(b)) => Value::Transform(mix_transform(a, b, t)),
		(Value::Shadows(a), Value::Shadows(b)) => Value::Shadows(mix_shadows(a, b, t)),
		_ => return None,
	})
}

/// 長さと割合を別々に混ぜる。
fn mix_length(a: Length, b: Length, t: f32) -> Length {
	Length {
		px: lerp(a.px, b.px, t),
		percent: lerp(a.percent, b.percent, t),
	}
}

/// アルファを乗算してから色を混ぜる。透明な色に引きずられて濁るのを防ぐ。
fn mix_color(a: Color, b: Color, t: f32) -> Color {
	let alpha = lerp(a.a, b.a, t);

	if alpha <= 0.0 {
		return Color::TRANSPARENT;
	}

	let channel = |x: f32, y: f32| lerp(x * a.a, y * b.a, t) / alpha;

	Color::rgba(
		channel(a.r, b.r),
		channel(a.g, b.g),
		channel(a.b, b.b),
		alpha,
	)
}

/// 何も変えない、同じ種類の変形を返す。
fn neutral(op: &TransformOp) -> TransformOp {
	match op {
		TransformOp::Translate(..) => TransformOp::Translate(Length::ZERO, Length::ZERO),
		TransformOp::Scale(..) => TransformOp::Scale(1.0, 1.0),
		TransformOp::Rotate(_) => TransformOp::Rotate(0.0),
		TransformOp::Skew(..) => TransformOp::Skew(0.0, 0.0),
		TransformOp::Matrix(_) | TransformOp::Mix(_) => TransformOp::Matrix(Transform::IDENTITY),
	}
}

/// 同じ種類の変形を混ぜる。種類が違えば `None`。
fn mix_op(from: &TransformOp, to: &TransformOp, t: f32) -> Option<TransformOp> {
	Some(match (from, to) {
		(TransformOp::Translate(a, b), TransformOp::Translate(c, d)) => {
			TransformOp::Translate(mix_length(*a, *c, t), mix_length(*b, *d, t))
		}
		(TransformOp::Scale(a, b), TransformOp::Scale(c, d)) => {
			TransformOp::Scale(lerp(*a, *c, t), lerp(*b, *d, t))
		}
		(TransformOp::Rotate(a), TransformOp::Rotate(b)) => TransformOp::Rotate(lerp(*a, *b, t)),
		(TransformOp::Skew(a, b), TransformOp::Skew(c, d)) => {
			TransformOp::Skew(lerp(*a, *c, t), lerp(*b, *d, t))
		}
		(TransformOp::Matrix(a), TransformOp::Matrix(b)) => {
			TransformOp::Matrix(mix_matrix(a, b, t))
		}
		_ => return None,
	})
}

/// 同じ順に並んだ変形を1つずつ混ぜる。短い方は、何も変えない変形で補う。
/// 種類の違う変形があれば、そこから後ろをまとめて1つの行列として混ぜる。
fn mix_transform(a: &[TransformOp], b: &[TransformOp], t: f32) -> Vec<TransformOp> {
	let mut mixed = Vec::new();

	for index in 0..a.len().max(b.len()) {
		let op = match (a.get(index), b.get(index)) {
			(Some(from), Some(to)) => mix_op(from, to, t),
			(Some(from), None) => mix_op(from, &neutral(from), t),
			(None, Some(to)) => mix_op(&neutral(to), to, t),
			(None, None) => unreachable!("長い方の範囲だけを調べる"),
		};

		match op {
			Some(op) => mixed.push(op),
			None => {
				let rest = |ops: &[TransformOp]| ops.get(index..).unwrap_or_default().to_vec();

				// 端では元の並びをそのまま使い、丸めの違いを出さない。
				if t == 0.0 {
					mixed.extend(rest(a));
				} else if t == 1.0 {
					mixed.extend(rest(b));
				} else {
					mixed.push(TransformOp::Mix(Rc::new(TransformMix {
						from: rest(a),
						to: rest(b),
						at: t,
					})));
				}

				break;
			}
		}
	}

	mixed
}

/// 影を1つずつ混ぜる。足りない影は、広がりのない透明な影で補う。
fn mix_shadows(a: &[Shadow], b: &[Shadow], t: f32) -> Vec<Shadow> {
	let clear = Shadow {
		x: 0.0,
		y: 0.0,
		blur: 0.0,
		spread: 0.0,
		color: Color::TRANSPARENT,
	};

	(0..a.len().max(b.len()))
		.map(|index| {
			let (from, to) = match (a.get(index), b.get(index)) {
				(Some(from), Some(to)) => (*from, *to),
				(Some(from), None) => (*from, clear),
				(None, Some(to)) => (clear, *to),
				(None, None) => unreachable!("長い方の範囲だけを調べる"),
			};

			Shadow {
				x: lerp(from.x, to.x, t),
				y: lerp(from.y, to.y, t),
				blur: lerp(from.blur, to.blur, t),
				spread: lerp(from.spread, to.spread, t),
				color: mix_color(from.color, to.color, t),
			}
		})
		.collect()
}
