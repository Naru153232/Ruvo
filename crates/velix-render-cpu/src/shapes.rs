//! 境界の型を、vello_cpuの図形と色に直す。

use velix_platform as api;
use vello_cpu::PaintType;
use vello_cpu::color::{AlphaColor, Srgb};
use vello_cpu::kurbo::{Affine, BezPath, Point, Rect, RoundedRectRadii, Shape};
use vello_cpu::peniko::{ColorStop, Gradient};

/// 曲線を直線の集まりにするときの誤差。
const TOLERANCE: f64 = 0.05;

/// 四角形を変換する。
pub fn rect(rect: api::Rect) -> Rect {
	let (x, y) = (f64::from(rect.x), f64::from(rect.y));

	Rect::new(x, y, x + f64::from(rect.width), y + f64::from(rect.height))
}

/// 色を変換する。
pub fn color(color: api::Color) -> AlphaColor<Srgb> {
	AlphaColor::new([color.r, color.g, color.b, color.a])
}

/// 変形を変換する。
pub fn affine(transform: &api::Transform) -> Affine {
	Affine::new(transform.0.map(f64::from))
}

/// 角丸の四角形をパスにする。
pub fn path(shape: &api::RoundedRect) -> BezPath {
	let [top_left, top_right, bottom_right, bottom_left] = shape.radii.map(f64::from);
	let radii = RoundedRectRadii::new(top_left, top_right, bottom_right, bottom_left);

	match shape.radii == [0.0; 4] {
		true => rect(shape.rect).to_path(TOLERANCE),
		false => rect(shape.rect).to_rounded_rect(radii).to_path(TOLERANCE),
	}
}

/// 四角形の4点をパスにする。
pub fn quad_path(points: &[api::Point; 4]) -> BezPath {
	let mut path = BezPath::new();

	path.move_to(point(points[0]));

	for next in &points[1..] {
		path.line_to(point(*next));
	}

	path.close_path();
	path
}

/// 点を変換する。
fn point(point: api::Point) -> Point {
	Point::new(point.x.into(), point.y.into())
}

/// 影が四角形の外側へ広がる長さを返す。標準偏差の3倍より外側は、ほとんど見えない。
pub fn shadow_reach(deviation: f32) -> f64 {
	f64::from(deviation) * 3.0 + 1.0
}

/// 影が見える範囲から、影を描かない部分を抜いたパスを返す。偶奇の規則で塗る。
pub fn shadow_path(
	shape: &api::RoundedRect,
	deviation: f32,
	cutout: Option<&api::RoundedRect>,
) -> BezPath {
	let reach = shadow_reach(deviation);
	let mut area = rect(shape.rect).inflate(reach, reach).to_path(TOLERANCE);

	if let Some(cutout) = cutout {
		area.extend(path(cutout));
	}

	area
}

/// 塗り方を変換する。
pub fn brush_paint(brush: &api::Brush) -> PaintType {
	match brush {
		api::Brush::Solid(solid) => color(*solid).into(),
		api::Brush::Linear { from, to, stops } => {
			let stops: Vec<ColorStop> = stops
				.iter()
				.map(|(offset, stop)| ColorStop::from((*offset, color(*stop))))
				.collect();

			Gradient::new_linear(point(*from), point(*to))
				.with_stops(&*stops)
				.into()
		}
	}
}

/// 画像の画素を、`target` いっぱいに広げる変形を返す。
pub fn fit_image(target: api::Rect, width: u16, height: u16) -> Affine {
	let scale = |length: f32, pixels: u16| f64::from(length) / f64::from(pixels.max(1));

	Affine::translate((f64::from(target.x), f64::from(target.y)))
		* Affine::scale_non_uniform(scale(target.width, width), scale(target.height, height))
}
