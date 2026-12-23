//! `canvas` 要素の `commands` 属性を検証し、描く図形の並びにする。
//!
//! 座標と長さは論理ピクセルで、要素の余白の内側の左上を原点とする。
//! 読めない命令は飛ばして説明を返し、残りは描く。

use serde::Deserialize;
use serde_json::Value;
use velix_platform::{Color, Point, Rect, RoundedRect};

use crate::css::{token, value};

/// 1つの要素で描ける命令の数。
const MAX_COMMANDS: usize = 20_000;
/// 座標と長さの絶対値の上限。計算の途中で無限大になる値を、描画側へ渡さない。
const MAX_LENGTH: f32 = 1_000_000.0;
/// 線の太さの既定値。
const LINE_WIDTH: f32 = 1.0;

/// 検証の済んだ1つの命令。
pub struct Item {
	pub opacity: f32,
	pub shape: Shape,
}

/// 描く図形。
pub enum Shape {
	/// 四角形、角丸の四角形、円。線は辺の中央に引く。
	Box {
		shape: RoundedRect,
		fill: Option<Ink>,
		stroke: Option<(Ink, f32)>,
	},
	Line {
		from: Point,
		to: Point,
		width: f32,
		round: bool,
		ink: Ink,
	},
	/// `at` は、1行目の上端の、`align` で決まる位置。
	Text {
		at: Point,
		text: String,
		ink: Ink,
		size: Option<f32>,
		weight: Option<u16>,
		align: Align,
	},
	Image {
		source: String,
		shape: RoundedRect,
	},
}

/// 塗る色。要素の文字の色は、描くときに決まる。
#[derive(Clone, Copy)]
pub enum Ink {
	Current,
	Fixed(Color),
}

/// 指定した位置に合わせる、文字の側。
#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Align {
	#[default]
	Start,
	Center,
	End,
}

/// 線の端の形。
#[derive(Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Cap {
	#[default]
	Butt,
	Round,
}

/// SDKから届いた形のままの命令。
#[derive(Deserialize)]
#[serde(
	tag = "type",
	rename_all = "lowercase",
	rename_all_fields = "camelCase"
)]
enum Raw {
	Rect {
		x: f32,
		y: f32,
		width: f32,
		height: f32,
		#[serde(default)]
		radius: f32,
		fill: Option<String>,
		stroke: Option<String>,
		line_width: Option<f32>,
	},
	Circle {
		x: f32,
		y: f32,
		radius: f32,
		fill: Option<String>,
		stroke: Option<String>,
		line_width: Option<f32>,
	},
	Line {
		x1: f32,
		y1: f32,
		x2: f32,
		y2: f32,
		stroke: Option<String>,
		line_width: Option<f32>,
		#[serde(default)]
		cap: Cap,
	},
	Text {
		x: f32,
		y: f32,
		text: String,
		fill: Option<String>,
		size: Option<f32>,
		weight: Option<u16>,
		#[serde(default)]
		align: Align,
	},
	Image {
		x: f32,
		y: f32,
		width: f32,
		height: f32,
		src: String,
		#[serde(default)]
		radius: f32,
	},
}

/// `commands` 属性を読む。問題があれば、最初の1件の説明も返す。
pub fn read(json: &str) -> (Vec<Item>, Option<String>) {
	let values: Vec<Value> = match serde_json::from_str(json) {
		Ok(values) => values,
		Err(error) => {
			return (
				Vec::new(),
				Some(format!("Canvas の命令を読めません: {error}")),
			);
		}
	};
	let mut problem = (values.len() > MAX_COMMANDS)
		.then(|| format!("Canvas の命令は {MAX_COMMANDS} 件までです。残りは描きません"));
	let mut items = Vec::with_capacity(values.len().min(MAX_COMMANDS));

	for (index, value) in values.into_iter().take(MAX_COMMANDS).enumerate() {
		match read_item(value) {
			Ok(item) => items.push(item),
			Err(error) => {
				problem.get_or_insert_with(|| {
					format!("Canvas の {} 番目の命令を描けません: {error}", index + 1)
				});
			}
		}
	}

	(items, problem)
}

/// 1つの命令を読む。
fn read_item(value: Value) -> Result<Item, String> {
	let opacity = match value.get("opacity") {
		None | Some(Value::Null) => 1.0,
		Some(opacity) => opacity.as_f64().ok_or("opacity が数ではありません")? as f32,
	};
	let raw = serde_json::from_value(value).map_err(|error| error.to_string())?;

	Ok(Item {
		opacity: opacity.clamp(0.0, 1.0),
		shape: read_shape(raw)?,
	})
}

/// 数と色を検証し、描く形にする。
fn read_shape(raw: Raw) -> Result<Shape, String> {
	Ok(match raw {
		Raw::Rect {
			x,
			y,
			width,
			height,
			radius,
			fill,
			stroke,
			line_width,
		} => read_box(
			rounded(x, y, width, height, radius)?,
			fill,
			stroke,
			line_width,
		)?,
		Raw::Circle {
			x,
			y,
			radius,
			fill,
			stroke,
			line_width,
		} => {
			let side = length("radius", radius)? * 2.0;

			read_box(
				rounded(x - radius, y - radius, side, side, radius)?,
				fill,
				stroke,
				line_width,
			)?
		}
		Raw::Line {
			x1,
			y1,
			x2,
			y2,
			stroke,
			line_width,
			cap,
		} => Shape::Line {
			from: point(x1, y1)?,
			to: point(x2, y2)?,
			width: length("lineWidth", line_width.unwrap_or(LINE_WIDTH))?,
			round: cap == Cap::Round,
			ink: ink(stroke)?.unwrap_or(Ink::Current),
		},
		Raw::Text {
			x,
			y,
			text,
			fill,
			size,
			weight,
			align,
		} => Shape::Text {
			at: point(x, y)?,
			text,
			ink: ink(fill)?.unwrap_or(Ink::Current),
			size: size.map(|size| length("size", size)).transpose()?,
			weight: weight.map(|weight| weight.clamp(100, 900)),
			align,
		},
		Raw::Image {
			x,
			y,
			width,
			height,
			src,
			radius,
		} => Shape::Image {
			source: src,
			shape: rounded(x, y, width, height, radius)?,
		},
	})
}

/// 塗りと線を持つ図形にする。どちらの指定もなければ、要素の文字の色で塗る。
fn read_box(
	shape: RoundedRect,
	fill: Option<String>,
	stroke: Option<String>,
	line_width: Option<f32>,
) -> Result<Shape, String> {
	let width = length("lineWidth", line_width.unwrap_or(LINE_WIDTH))?;
	let stroke = ink(stroke)?.map(|ink| (ink, width));
	let fill = ink(fill)?.or(stroke.is_none().then_some(Ink::Current));

	Ok(Shape::Box {
		shape,
		fill,
		stroke,
	})
}

/// 角丸の四角形を作る。半径は、短い辺の半分までにする。
fn rounded(x: f32, y: f32, width: f32, height: f32, radius: f32) -> Result<RoundedRect, String> {
	let at = point(x, y)?;
	let (width, height) = (length("width", width)?, length("height", height)?);
	let radius = length("radius", radius)?.min(width.min(height) / 2.0);

	Ok(RoundedRect {
		rect: Rect::new(at.x, at.y, width, height),
		radii: [radius; 4],
	})
}

/// 座標を検証する。
fn point(x: f32, y: f32) -> Result<Point, String> {
	if x.abs() <= MAX_LENGTH && y.abs() <= MAX_LENGTH {
		return Ok(Point { x, y });
	}

	Err(format!(
		"座標は -{MAX_LENGTH} から {MAX_LENGTH} の範囲で指定してください"
	))
}

/// 長さを検証する。
fn length(name: &str, value: f32) -> Result<f32, String> {
	if (0.0..=MAX_LENGTH).contains(&value) {
		return Ok(value);
	}

	Err(format!(
		"{name} は 0 から {MAX_LENGTH} の範囲で指定してください"
	))
}

/// CSSの書き方の色を読む。
fn ink(text: Option<String>) -> Result<Option<Ink>, String> {
	let Some(text) = text else {
		return Ok(None);
	};

	if text.trim().eq_ignore_ascii_case("currentcolor") {
		return Ok(Some(Ink::Current));
	}

	let color = match token::tokenize(&text).as_deref() {
		Some([token]) => value::color(token, Color::BLACK),
		_ => None,
	};

	color
		.map(|color| Some(Ink::Fixed(color)))
		.ok_or_else(|| format!("色を読めません: {text}"))
}
