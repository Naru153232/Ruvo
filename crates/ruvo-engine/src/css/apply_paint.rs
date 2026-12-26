//! 背景、枠線、影、変形など、見た目のプロパティ。

use ruvo_platform::Transform;

use super::apply::{Applied, Context, color, four, keyword, side, single};
use super::apply_filter::filters;
use super::background::background;
use super::color_space;
use super::style::{Line, ObjectFit, Shadow, Style, TransformOp};
use super::token::Tok;
use super::value::{Length, angle, limit_number};

const OBJECT_FIT: &[(&str, ObjectFit)] = &[
	("fill", ObjectFit::Fill),
	("contain", ObjectFit::Contain),
	("cover", ObjectFit::Cover),
	("none", ObjectFit::None),
	("scale-down", ObjectFit::ScaleDown),
];

/// 角の名前。`PaintStyle::radius` と同じ順。
pub(super) const CORNERS: [&str; 4] = ["top-left", "top-right", "bottom-right", "bottom-left"];

/// このファイルが扱うプロパティなら反映する。
pub fn apply(style: &mut Style, name: &str, value: &[Tok], cx: &Context<'_>) -> Option<Applied> {
	if name.starts_with("border") {
		return border(style, name, value, cx);
	}

	if name != "background-color" && name.starts_with("background") {
		return background(style, name, value, cx).map(Applied::from);
	}

	let done = match name {
		"background-color" => single(value)
			.and_then(|token| Some((color(style, token)?, is_wide(style, token))))
			.map(|(value, wide)| {
				(style.paint.background, style.paint.wide_background) = (value, wide);
			}),
		"filter" => filters(style, value, cx).map(|value| style.paint.filter = value),
		"backdrop-filter" | "-webkit-backdrop-filter" => {
			filters(style, value, cx).map(|value| style.paint.backdrop_filter = value)
		}
		"box-shadow" => shadows(style, value, cx).map(|value| style.paint.shadows = value),
		"opacity" => match value {
			[Tok::Percent(value)] => Some(*value),
			[token] => cx.units.number(token),
			_ => None,
		}
		.map(|value| style.paint.opacity = value.clamp(0.0, 1.0)),
		"transform" => transform(value, cx).map(|value| style.paint.transform = value),
		"translate" | "scale" => single_transform(name, value, cx).map(|value| match name {
			"scale" => style.paint.scale = value,
			_ => style.paint.translate = value,
		}),
		"rotate" => {
			// 平面では、`z` 軸の指定は省略したときと同じ。
			let angle = match value {
				[axis, angle] if axis.is("z") => std::slice::from_ref(angle),
				value => value,
			};

			single_transform(name, angle, cx).map(|value| style.paint.rotate = value)
		}
		"transform-origin" => origin(value, cx).map(|value| style.paint.origin = value),
		"z-index" => match value {
			[token] if token.is("auto") => Some(None),
			[token] => cx.units.number(token).map(|value| Some(value as i32)),
			_ => None,
		}
		.map(|value| style.paint.z_index = value),
		"-ruvo-top-layer" => keyword(value, &[("none", false), ("auto", true)])
			.map(|value| style.paint.top_layer = value),
		"object-fit" => keyword(value, OBJECT_FIT).map(|value| style.paint.object_fit = value),
		"tint-color" => match value {
			[token] if token.is("none") => Some(None),
			[token] => color(style, token).map(Some),
			_ => None,
		}
		.map(|value| style.paint.tint_color = value),
		_ => return None,
	};

	Some(done.into())
}

/// 枠線と角丸のプロパティ。
fn border(style: &mut Style, name: &str, value: &[Tok], cx: &Context<'_>) -> Option<Applied> {
	let part = name.strip_prefix("border").unwrap_or_default();
	let part = part.strip_prefix('-').unwrap_or(part);

	if let Some(corner) = part.strip_suffix("radius") {
		let done = match CORNERS
			.iter()
			.position(|name| corner.strip_suffix('-') == Some(name))
		{
			Some(corner) => match value {
				[both] => cx.positive(both).map(|radius| [radius; 2]),
				[across, down] => cx
					.positive(across)
					.zip(cx.positive(down))
					.map(<[_; 2]>::from),
				_ => None,
			}
			.map(|radius| style.paint.radius[corner] = radius),
			None if corner.is_empty() => corners(value, cx).map(|all| style.paint.radius = all),
			None => return None,
		};

		return Some(done.into());
	}

	let (sides, kind) = border_part(part)?;
	let done = match kind {
		"" => border_shorthand(style, &sides, value, cx),
		"width" => four(value, |token| cx.line_width(token)).map(|all| {
			for side in sides {
				style.layout.set_border(side, |line| line.width = all[side]);
			}
		}),
		"color" => four(value, |token| {
			Some((color(style, token)?, is_wide(style, token)))
		})
		.map(|all| {
			for side in sides {
				style.paint.border_color[side] = Some(all[side].0);
				style.paint.wide_border[side] = all[side].1;
			}
		}),
		// 線の種類は実線だけを描く。
		"style" => four(value, line_visible).map(|all| {
			for side in sides {
				style
					.layout
					.set_border(side, |line| line.visible = all[side]);
			}
		}),
		_ => return None,
	};

	Some(done.into())
}

/// `top-width` や `color` のような、`border-` の後を、辺の番号と種類に分ける。
pub(super) fn border_part(part: &str) -> Option<(Vec<usize>, &str)> {
	Some(match part.split_once('-') {
		Some((first, kind)) => (vec![side(first)?], kind),
		None => match side(part) {
			Some(side) => (vec![side], ""),
			None => (vec![0, 1, 2, 3], part),
		},
	})
}

/// 角丸の半径を、左上から時計回りに読む。`/` の後は縦の半径。
fn corners(value: &[Tok], cx: &Context<'_>) -> Option<[[Length; 2]; 4]> {
	let read = |part: &[Tok]| four(part, |token| cx.positive(token));
	let mut parts = value.split(|token| *token == Tok::Delim('/'));
	let across = read(parts.next()?)?;
	let down = match parts.next() {
		Some(part) => read(part)?,
		None => across,
	};

	(parts.next().is_none()).then(|| std::array::from_fn(|corner| [across[corner], down[corner]]))
}

/// 途中の値を Oklab で混ぜる書き方の色かを返す。`currentColor` は文字の色の書き方に従う。
pub(super) fn is_wide(style: &Style, token: &Tok) -> bool {
	match token.is("currentcolor") {
		true => style.text.wide_color,
		false => color_space::oklab_mixed(token).is_some(),
	}
}

/// 線の種類を、描くかどうかにする。
fn line_visible(token: &Tok) -> Option<bool> {
	match token.ident()? {
		"none" | "hidden" => Some(false),
		"solid" => Some(true),
		_ => None,
	}
}

/// `border: 1px solid 色` を読む。
fn border_shorthand(
	style: &mut Style,
	sides: &[usize],
	value: &[Tok],
	cx: &Context<'_>,
) -> Option<()> {
	let (mut line, mut paint) = (Line::default(), None);
	let mut wide = style.text.wide_color;

	for token in value {
		if let Some(visible) = line_visible(token) {
			line.visible = visible;
		} else if let Some(value) = cx.line_width(token) {
			line.width = value;
		} else {
			paint = Some(color(style, token)?);
			wide = is_wide(style, token);
		}
	}

	for side in sides {
		style.layout.set_border(*side, |old| *old = line);
		style.paint.border_color[*side] = paint;
		style.paint.wide_border[*side] = wide;
	}

	(!value.is_empty()).then_some(())
}

/// 影の一覧を読む。`inset` には対応しない。
fn shadows(style: &Style, value: &[Tok], cx: &Context<'_>) -> Option<Vec<Shadow>> {
	if single(value).is_some_and(|token| token.is("none")) {
		return Some(Vec::new());
	}

	value
		.split(|token| *token == Tok::Comma)
		.map(|part| {
			let mut lengths = Vec::new();
			let (mut paint, mut wide) = (style.color(), style.text.wide_color);

			for token in part {
				match cx.units.pixels(token) {
					Some(length) => lengths.push(length),
					None => {
						paint = color(style, token)?;
						wide = is_wide(style, token);
					}
				}
			}

			let at = |index: usize| lengths.get(index).copied().unwrap_or(0.0);

			((2..=4).contains(&lengths.len()) && at(2) >= 0.0).then(|| Shadow {
				x: at(0),
				y: at(1),
				blur: at(2),
				spread: at(3),
				color: paint,
				wide,
			})
		})
		.collect()
}

/// `transform` の関数の並びを読む。3次元の変形には対応しない。
fn transform(value: &[Tok], cx: &Context<'_>) -> Option<Vec<TransformOp>> {
	if single(value).is_some_and(|token| token.is("none")) {
		return Some(Vec::new());
	}

	value
		.iter()
		.map(|token| match token {
			Tok::Func(name, args) => transform_op(name, args, cx),
			_ => None,
		})
		.collect()
}

/// `translate`、`rotate`、`scale` の値を、同じ名前の変形の関数として読む。
fn single_transform(name: &str, value: &[Tok], cx: &Context<'_>) -> Option<Vec<TransformOp>> {
	if single(value).is_some_and(|token| token.is("none")) {
		return Some(Vec::new());
	}

	// 3つ目の値は奥行きなので、0のときだけ受け付ける。
	let value = match value {
		[x, y, z] if cx.units.number(z) == Some(0.0) || cx.units.pixels(z) == Some(0.0) => {
			&[x.clone(), y.clone()][..]
		}
		value => value,
	};

	transform_op(name, value, cx).map(|op| vec![op])
}

/// 変形の関数を1つ読む。
fn transform_op(name: &str, args: &[Tok], cx: &Context<'_>) -> Option<TransformOp> {
	let args: Vec<&Tok> = args.iter().filter(|token| **token != Tok::Comma).collect();
	let length = |index: usize| {
		args.get(index)
			.map_or(Some(Length::ZERO), |t| cx.units.length(t))
	};
	let number = |index: usize| {
		args.get(index).and_then(|token| match token {
			Tok::Percent(value) => Some(limit_number(*value)),
			token => cx.units.number(token),
		})
	};
	let first_angle = || args.first().and_then(|token| angle(token));

	Some(match (name, args.len()) {
		("translate", 1 | 2) => TransformOp::Translate(length(0)?, length(1)?),
		("translatex", 1) => TransformOp::Translate(length(0)?, Length::ZERO),
		("translatey", 1) => TransformOp::Translate(Length::ZERO, length(0)?),
		("scale", 1) => TransformOp::Scale(number(0)?, number(0)?),
		("scale", 2) => TransformOp::Scale(number(0)?, number(1)?),
		("scalex", 1) => TransformOp::Scale(number(0)?, 1.0),
		("scaley", 1) => TransformOp::Scale(1.0, number(0)?),
		("rotate" | "rotatez", 1) => TransformOp::Rotate(first_angle()?),
		("skewx", 1) => TransformOp::Skew(first_angle()?, 0.0),
		("skewy", 1) => TransformOp::Skew(0.0, first_angle()?),
		("matrix", 6) => {
			let mut matrix = [0.0; 6];

			for (index, value) in matrix.iter_mut().enumerate() {
				*value = number(index)?;
			}

			TransformOp::Matrix(Transform(matrix))
		}
		_ => return None,
	})
}

/// `transform-origin` を読む。
fn origin(value: &[Tok], cx: &Context<'_>) -> Option<[Length; 2]> {
	let mut origin = [Length::percent(0.5); 2];

	for (index, token) in value.iter().enumerate() {
		let (axis, length) = match token.ident() {
			Some("left") => (0, Length::ZERO),
			Some("right") => (0, Length::percent(1.0)),
			Some("top") => (1, Length::ZERO),
			Some("bottom") => (1, Length::percent(1.0)),
			Some("center") => continue,
			_ => (index, cx.units.length(token)?),
		};

		*origin.get_mut(axis)? = length;
	}

	(!value.is_empty()).then_some(origin)
}
