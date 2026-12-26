//! 背景、枠線、影、変形など、見た目のプロパティ。

use std::rc::Rc;

use ruvo_platform::{Color, Transform};

use super::apply::{Applied, Context, color, four, keyword, side, single};
use super::apply_filter::filters;
use super::color_space;
use super::style::{Gradient, GradientLine, Line, ObjectFit, Radial, Shadow, Style, TransformOp};
use super::token::Tok;
use super::value::{Length, angle, limit_number};
use crate::motion::property::mix_color;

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

	let done = match name {
		"background" => background(style, value, cx),
		"background-color" => single(value)
			.and_then(|token| Some((color(style, token)?, is_wide(style, token))))
			.map(|(value, wide)| {
				(style.paint.background, style.paint.wide_background) = (value, wide);
			}),
		"background-image" => match value {
			[token] if token.is("none") => Some((None, None)),
			[token] => match url(token) {
				Some(url) => Some((None, Some(url))),
				None => gradient(style, token, cx).map(|gradient| (Some(gradient), None)),
			},
			_ => None,
		}
		.map(|(gradient, url)| {
			(style.paint.gradient, style.paint.background_url) = (gradient, url);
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

/// `background` の省略形を読む。色、グラデーション、`url()` に対応する。
fn background(style: &mut Style, value: &[Tok], cx: &Context<'_>) -> Option<()> {
	let (mut fill, mut image, mut link) = (Color::TRANSPARENT, None, None);
	let mut wide = false;

	for token in value {
		if token.is("none") {
			continue;
		}

		if let Some(value) = url(token) {
			link = Some(value);
			continue;
		}

		match color(style, token) {
			Some(value) => (fill, wide) = (value, is_wide(style, token)),
			None => image = Some(gradient(style, token, cx)?),
		}
	}

	style.paint.background = fill;
	style.paint.wide_background = wide;
	style.paint.gradient = image;
	style.paint.background_url = link;
	(!value.is_empty()).then_some(())
}

/// `url()` の指定先を返す。
fn url(token: &Tok) -> Option<Rc<str>> {
	match token {
		Tok::Func(name, args) if &**name == "url" => match args.as_slice() {
			[Tok::Str(url)] => Some(url.clone()),
			_ => None,
		},
		_ => None,
	}
}

/// `linear-gradient()` と `radial-gradient()` を読む。
fn gradient(style: &Style, token: &Tok, cx: &Context<'_>) -> Option<Gradient> {
	let Tok::Func(name, args) = token else {
		return None;
	};

	let radial = match &**name {
		"linear-gradient" => false,
		"radial-gradient" => true,
		_ => return None,
	};

	let mut parts = args.split(|token| *token == Tok::Comma).peekable();
	let direction = match radial {
		true => None,
		false => parts.peek().and_then(|part| gradient_line(part)),
	};
	// 先頭が色でなければ、形と中心の指定。
	let first = parts.peek().and_then(|part| part.first());
	let has_shape = radial && first.is_some_and(|token| color(style, token).is_none());
	let shape = match (radial, has_shape) {
		(false, _) => None,
		(true, false) => Some(radial_shape(&[], cx)?),
		(true, true) => Some(radial_shape(parts.peek()?, cx)?),
	};

	if direction.is_some() || has_shape {
		parts.next();
	}

	let mut stops: Vec<(Option<f32>, Color)> = Vec::new();
	// 新しい書き方の色が1つでもあれば、すべての色をOklabで混ぜる。
	let mut uses_oklab = false;

	for part in parts {
		let (first, positions) = part.split_first()?;
		let wide = color_space::oklab_mixed(first);

		uses_oklab |= wide.is_some();

		let color = match wide {
			Some(color) => color,
			None => color(style, first)?,
		};

		if positions.is_empty() {
			stops.push((None, color));
		}

		for position in positions {
			let Tok::Percent(position) = position else {
				return None;
			};

			stops.push((Some(*position), color));
		}
	}

	let stops = fill_stops(stops)?;
	let stops = match uses_oklab {
		true => color_space::oklab_stops(&stops),
		false => stops,
	};

	Some(Gradient {
		line: direction.unwrap_or(GradientLine::Angle(std::f32::consts::PI)),
		radial: shape,
		stops: visible_stops(stops, radial),
	})
}

/// `circle closest-side at 50% 0` のような指定を読む。大きさの数値は未対応。
fn radial_shape(tokens: &[Tok], cx: &Context<'_>) -> Option<Radial> {
	let mut shape = Radial {
		circle: false,
		farthest: true,
		corner: true,
		at: [Length::percent(0.5); 2],
	};
	let mut tokens = tokens.iter();

	while let Some(token) = tokens.next() {
		if token.is("at") {
			let rest: Vec<&Tok> = tokens.collect();

			shape.at = position(&rest, cx)?;
			break;
		}

		match token {
			token if token.is("circle") => shape.circle = true,
			token if token.is("ellipse") => shape.circle = false,
			token if token.is("closest-side") => (shape.farthest, shape.corner) = (false, false),
			token if token.is("closest-corner") => (shape.farthest, shape.corner) = (false, true),
			token if token.is("farthest-side") => (shape.farthest, shape.corner) = (true, false),
			token if token.is("farthest-corner") => (shape.farthest, shape.corner) = (true, true),
			_ => return None,
		}
	}

	Some(shape)
}

/// 中心の位置を、横と縦の順に読む。
fn position(tokens: &[&Tok], cx: &Context<'_>) -> Option<[Length; 2]> {
	let read = |token: &Tok| match token {
		token if token.is("left") || token.is("top") => Some(Length::percent(0.0)),
		token if token.is("center") => Some(Length::percent(0.5)),
		token if token.is("right") || token.is("bottom") => Some(Length::percent(1.0)),
		token => cx.auto_length(token)?,
	};
	let half = Length::percent(0.5);
	let vertical = |token: &Tok| token.is("top") || token.is("bottom");

	match tokens {
		[one] if vertical(one) => Some([half, read(one)?]),
		[one] => Some([read(one)?, half]),
		[first, second] if vertical(first) => Some([read(second)?, read(first)?]),
		[first, second] => Some([read(first)?, read(second)?]),
		_ => None,
	}
}

/// `to right` や `45deg` を向きにする。
fn gradient_line(tokens: &[Tok]) -> Option<GradientLine> {
	if let [token] = tokens {
		return angle(token).map(GradientLine::Angle);
	}

	let (first, sides) = tokens.split_first()?;

	if !first.is("to") {
		return None;
	}

	let has = |name: &str| sides.iter().any(|token| token.is(name));
	let corner = |right, bottom| Some(GradientLine::Corner { right, bottom });
	let degrees: f32 = match (has("top"), has("right"), has("bottom"), has("left")) {
		(true, true, false, false) => return corner(true, false),
		(false, true, true, false) => return corner(true, true),
		(false, false, true, true) => return corner(false, true),
		(true, false, false, true) => return corner(false, false),
		(true, false, false, false) => 0.0,
		(false, true, false, false) => 90.0,
		(false, false, true, false) => 180.0,
		(false, false, false, true) => 270.0,
		_ => return None,
	};

	Some(GradientLine::Angle(degrees.to_radians()))
}

/// 省略された位置を等間隔に埋め、昇順にそろえる。位置は0より前や1より後にもなる。
fn fill_stops(mut stops: Vec<(Option<f32>, Color)>) -> Option<Vec<(f32, Color)>> {
	if stops.len() < 2 {
		return None;
	}

	let last = stops.len() - 1;
	let low = f32::NEG_INFINITY;

	stops[0].0.get_or_insert(0.0);
	stops[last].0.get_or_insert(1.0);
	let mut out: Vec<(f32, Color)> = Vec::with_capacity(stops.len());

	for (index, (position, color)) in stops.iter().enumerate() {
		let previous = out.last().map_or(low, |stop| stop.0);
		let position = position.unwrap_or_else(|| {
			let (ahead, end) = stops[index..]
				.iter()
				.enumerate()
				.find_map(|(ahead, stop)| Some((ahead, stop.0?)))
				.unwrap_or((1, 1.0));

			previous + (end - previous) / (ahead + 1) as f32
		});

		out.push((position.max(previous), *color));
	}

	Some(out)
}

/// 見えない範囲の色を除き、範囲の端に、そこでの色を置く。
///
/// ホストの描画は0から1の位置だけを扱う。円形では1より外側も見えるので、描くときに円を広げる。
fn visible_stops(stops: Vec<(f32, Color)>, radial: bool) -> Vec<(f32, Color)> {
	let end = if radial { f32::INFINITY } else { 1.0 };
	let is_visible = |at: f32| (0.0..=end).contains(&at);

	if stops.iter().all(|(at, _)| is_visible(*at)) {
		return stops;
	}

	let first = stops[0];
	let last = stops[stops.len() - 1];
	let color_at = |edge: f32| {
		let pair = stops
			.windows(2)
			.find(|pair| (pair[0].0..pair[1].0).contains(&edge));

		match pair {
			Some([(start, from), (stop, to)]) => {
				mix_color(*from, *to, (edge - start) / (stop - start))
			}
			_ if edge < first.0 => first.1,
			_ => last.1,
		}
	};
	let mut out = Vec::new();

	if first.0 < 0.0 {
		out.push((0.0, color_at(0.0)));
	}

	out.extend(stops.iter().copied().filter(|(at, _)| is_visible(*at)));

	if last.0 > end || out.len() < 2 {
		out.push((1.0, color_at(1.0)));
	}

	out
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
