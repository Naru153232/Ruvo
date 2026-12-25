//! 画像比較に使う画面と、画像の読み書きを共有する。フォントは自作のものだけを使う。

#![allow(dead_code, reason = "テストごとに使う部分が違う")]

use std::path::Path;
use std::sync::{Arc, OnceLock};

use velix_platform::*;
use velix_render_cpu::CpuRenderer;

/// 画像の命令に使う番号。
pub const PICTURE: ImageId = 7;

/// 比較用の画面の大きさ。
pub const SIZE: Size = Size {
	width: 160.0,
	height: 120.0,
};

/// 2x2の画像を読み込んだ描画器を作る。
pub fn renderer() -> CpuRenderer {
	let mut renderer = CpuRenderer::new();

	renderer.set_partial(true);

	let pixels = [
		[255, 0, 0, 255],
		[0, 0, 255, 255],
		[0, 128, 0, 128],
		[255, 255, 0, 255],
	];

	assert!(renderer.set_image(PICTURE, 2, 2, pixels.as_flattened()));
	renderer
}

/// 比較用の大きさの、薄い灰色の画面を作る。
pub fn scene(scale: f32, commands: Vec<Command>) -> Scene {
	Scene {
		size: SIZE,
		scale,
		background: Color::from_rgba8(244, 246, 250, 255),
		commands,
	}
}

/// 角の半径がすべて同じ四角形を作る。
pub fn rounded(x: f32, y: f32, width: f32, height: f32, radius: f32) -> RoundedRect {
	RoundedRect::even(Rect::new(x, y, width, height), radius)
}

/// 1色で塗る。
pub fn fill(shape: impl Into<RoundedRect>, color: Color) -> Command {
	Command::Fill {
		shape: shape.into(),
		brush: Brush::Solid(color),
	}
}

/// `H`、`O`、`A` を並べた文字を作る。`x` と `y` は基線の左端。
pub fn text(x: f32, y: f32, size: f32, color: Color) -> GlyphRun {
	static BYTES: OnceLock<Arc<[u8]>> = OnceLock::new();
	let bytes = BYTES.get_or_init(|| include_bytes!("../golden/velix-test.ttf").as_slice().into());
	let glyph = |index: u32| Glyph {
		id: index + 1,
		x: x + index as f32 * size * 0.6,
		y,
	};

	GlyphRun {
		font: FontData {
			// 他のフォントの番号と重ならない、固定の番号。
			id: u64::MAX - 1,
			index: 0,
			bytes: Arc::new(bytes.clone()),
		},
		font_size: size,
		color,
		coords: Arc::from([]),
		skew: 0.0,
		embolden: false,
		glyphs: (0..3).map(glyph).collect(),
	}
}

/// 図形、枠線、グラデーションを並べる。
fn shapes() -> Vec<Command> {
	let [navy, orange] = [
		Color::from_rgba8(23, 34, 56, 255),
		Color::from_rgba8(230, 120, 40, 255),
	];
	let mut mixed = rounded(58.5, 8.25, 40.0, 30.0, 0.0);

	mixed.radii = [2.0, 8.0, 14.0, 0.0].map(|radius| Size {
		width: radius,
		height: radius,
	});
	vec![
		fill(Rect::new(8.0, 8.0, 40.0, 30.0), navy),
		fill(mixed, orange),
		fill(
			rounded(108.0, 8.0, 40.0, 30.0, 15.0),
			Color { a: 0.5, ..navy },
		),
		Command::Ring {
			outer: rounded(8.0, 48.0, 40.0, 30.0, 10.0),
			inner: rounded(11.0, 51.0, 34.0, 24.0, 7.0),
			color: orange,
		},
		Command::Quad {
			points: [(58.0, 48.0), (98.0, 48.0), (92.0, 54.0), (64.0, 54.0)]
				.map(|(x, y)| Point { x, y }),
			color: navy,
		},
		Command::Fill {
			shape: rounded(58.0, 60.0, 90.0, 18.0, 6.0),
			brush: Brush::Linear {
				from: Point { x: 58.0, y: 60.0 },
				to: Point { x: 148.0, y: 78.0 },
				stops: vec![
					(0.0, navy),
					(0.4, orange),
					(1.0, Color { a: 0.2, ..orange }),
				],
			},
		},
		Command::Image {
			id: PICTURE,
			rect: Rect::new(8.0, 86.0, 40.0, 28.0),
			clip: rounded(8.0, 86.0, 40.0, 28.0, 8.0),
		},
	]
}

/// 影と、影を描かない部分を並べる。
fn shadows() -> Vec<Command> {
	let shadow = |shape: RoundedRect, blur, cutout| Command::Shadow {
		shape,
		blur,
		color: Color {
			a: 0.6,
			..Color::BLACK
		},
		cutout,
	};
	let card = rounded(16.0, 16.0, 50.0, 36.0, 8.0);

	vec![
		shadow(rounded(16.0, 20.0, 50.0, 36.0, 8.0), 12.0, Some(card)),
		shadow(rounded(94.0, 16.0, 50.0, 36.0, 0.0), 0.0, None),
		shadow(rounded(20.0, 76.0, 120.0, 24.0, 12.0), 24.0, None),
	]
}

/// 切り抜き、不透明度、変形を重ねる。
fn layers() -> Vec<Command> {
	let [green, purple] = [
		Color::from_rgba8(30, 140, 90, 255),
		Color::from_rgba8(110, 60, 170, 255),
	];
	let turn = Transform::translate(112.0, 40.0)
		.then_inner(&Transform::rotate(0.4))
		.then_inner(&Transform::scale(1.2, 0.8));

	vec![
		Command::PushClip(rounded(8.0, 8.0, 56.0, 44.0, 12.0)),
		fill(Rect::new(0.0, 0.0, 40.0, 40.0), green),
		Command::PushOpacity(0.5),
		fill(Rect::new(24.0, 20.0, 60.0, 60.0), purple),
		fill(Rect::new(36.0, 28.0, 60.0, 60.0), green),
		Command::PopOpacity,
		Command::PopClip,
		Command::PushTransform(turn),
		Command::PushClip(Rect::new(-24.0, -24.0, 48.0, 40.0).into()),
		fill(rounded(-20.0, -20.0, 40.0, 60.0, 6.0), purple),
		Command::PushTransform(Transform::rotate(-0.4)),
		fill(Rect::new(-6.0, -6.0, 12.0, 12.0), green),
		Command::PopTransform,
		Command::PopClip,
		Command::PopTransform,
		Command::PushOpacity(0.7),
		fill(rounded(16.0, 72.0, 128.0, 36.0, 18.0), green),
		Command::PushOpacity(0.5),
		fill(Rect::new(40.0, 64.0, 40.0, 50.0), purple),
		Command::PopOpacity,
		Command::PopOpacity,
	]
}

/// 大きさ、傾き、太さ、変形の違う文字を並べる。
fn letters() -> Vec<Command> {
	let navy = Color::from_rgba8(23, 34, 56, 255);
	let [mut slanted, mut bold] = [text(70.0, 30.0, 24.0, navy), text(8.0, 64.0, 24.0, navy)];

	slanted.skew = 14.0;
	bold.embolden = true;
	let turn = Transform::translate(76.0, 100.0).then_inner(&Transform::rotate(-0.3));

	vec![
		Command::Glyphs(text(8.0, 30.3, 24.0, navy)),
		Command::Glyphs(slanted),
		Command::Glyphs(bold),
		Command::Glyphs(text(70.5, 60.0, 11.0, Color { a: 0.6, ..navy })),
		Command::PushTransform(turn),
		Command::Glyphs(text(0.0, 0.0, 32.0, navy)),
		Command::PopTransform,
	]
}

/// 見た目を固定する画面。名前は画像のファイル名に使う。
pub fn scenes() -> [(&'static str, Vec<Command>); 4] {
	[
		("shapes", shapes()),
		("shadows", shadows()),
		("layers", layers()),
		("letters", letters()),
	]
}

/// PNGをRGBA8として読む。
pub fn read_png(path: &Path) -> (u32, u32, Vec<u8>) {
	let file = std::fs::File::open(path).unwrap_or_else(|error| panic!("{path:?}: {error}"));
	let mut reader = png::Decoder::new(std::io::BufReader::new(file))
		.read_info()
		.unwrap();
	let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
	let info = reader.next_frame(&mut pixels).unwrap();

	assert_eq!(info.color_type, png::ColorType::Rgba);
	(info.width, info.height, pixels)
}

/// RGBA8をPNGで保存する。
pub fn write_png(path: &Path, width: u32, height: u32, pixels: &[u8]) {
	let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
	let mut encoder = png::Encoder::new(file, width, height);

	encoder.set_color(png::ColorType::Rgba);
	let mut writer = encoder.write_header().unwrap();

	writer.write_image_data(pixels).unwrap();
	writer.finish().unwrap();
}

/// 2枚の、成分ごとの差の最大値と、違う画素の数を返す。
pub fn difference(left: &[u8], right: &[u8]) -> (u8, usize) {
	assert_eq!(left.len(), right.len());
	let pairs = left.as_chunks::<4>().0.iter().zip(right.as_chunks::<4>().0);

	pairs.fold((0, 0), |(most, count), (a, b)| {
		let worst = (0..4).map(|i| a[i].abs_diff(b[i])).max().unwrap_or(0);

		(most.max(worst), count + usize::from(worst > 0))
	})
}
