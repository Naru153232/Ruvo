//! 描画命令を Canvas 2D に渡す [`Renderer`] と、文字の計測。

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use velix_platform::{
	Brush, Color, Command, Rect, RenderError, Renderer, RoundedRect, Scene, TextRun,
};

use super::ffi::{self, Shape};
use crate::text::{FontFile, FontKey, FontMetrics, Measure, css_string};

/// ブラウザ側に登録したフォントの番号。計測と描画で共有する。
#[derive(Clone, Default)]
pub struct FontTable(Rc<RefCell<Fonts>>);

#[derive(Default)]
struct Fonts {
	ids: HashMap<FontKey, u32>,
	/// アプリが加えた書体の名前。CSS の `font-family` の形で、コンマで始まる。
	fallback: String,
}

impl FontTable {
	/// 番号を返す。初めてのフォントは登録する。
	fn id(&self, font: &FontKey) -> u32 {
		if let Some(id) = self.0.borrow().ids.get(font) {
			return *id;
		}

		let mut fonts = self.0.borrow_mut();
		// 指定した書体にない文字は、OS のフォントより先にアプリの書体で探す。
		let id = ffi::font_register(&format!("{}{}", font.to_css(), fonts.fallback));

		fonts.ids.insert(font.clone(), id);
		id
	}
}

impl Measure for FontTable {
	/// `measureText` で測る。
	fn width(&self, font: &FontKey, letter_spacing: f32, text: &str) -> f32 {
		ffi::font_width(self.id(font), letter_spacing, text)
	}

	/// フォントが持つ高さを読む。
	fn metrics(&self, font: &FontKey) -> FontMetrics {
		let (ascent, descent) = ffi::font_metrics(self.id(font));

		FontMetrics { ascent, descent }
	}

	/// すべての別名で登録する。
	fn add_font(&self, file: &FontFile, bytes: &[u8]) -> Result<(), String> {
		for family in &file.families {
			if !ffi::font_add(family, &file.weight, file.italic, bytes) {
				return Err("ブラウザがこのフォントを読めません".to_owned());
			}
		}

		let mut fonts = self.0.borrow_mut();
		// 別名はどれも同じ書体なので、候補には1つだけ加える。
		let name = format!(", {}", css_string(&file.families[0]));

		if !fonts.fallback.contains(&name) {
			fonts.fallback.push_str(&name);
			fonts.ids.clear();
		}

		Ok(())
	}
}

pub struct CanvasRenderer {
	fonts: FontTable,
}

impl CanvasRenderer {
	/// 計測と同じフォントの一覧を使って作る。
	pub fn new(fonts: FontTable) -> Self {
		Self { fonts }
	}

	/// 命令を1つ描く。
	fn draw(&self, command: &Command) {
		match command {
			Command::Fill { shape, brush } => draw_fill(shape, brush),
			Command::Ring {
				outer,
				inner,
				color,
			} => ffi::draw_ring(&flatten(outer), &flatten(inner), pack(*color)),
			Command::Quad { points, color } => {
				let [a, b, c, d] = points;
				let points = [a.x, a.y, b.x, b.y, c.x, c.y, d.x, d.y];

				ffi::draw_quad(&points, pack(*color));
			}
			Command::Shadow {
				shape,
				blur,
				color,
				cutout,
			} => {
				let cutout = cutout.as_ref().map(flatten);

				ffi::draw_shadow(&flatten(shape), *blur, pack(*color), cutout.as_ref());
			}
			// 字形を直接描く方法が Canvas にはなく、Web の文字の配置もこの命令を作らない。
			Command::Glyphs(_) => {}
			Command::Text(run) => self.draw_text(run),
			Command::Image { id, rect, clip } => {
				let rect = [rect.x, rect.y, rect.width, rect.height];

				ffi::draw_image(*id, &rect, &flatten(clip));
			}
			Command::PushClip(shape) => ffi::draw_push_clip(&flatten(shape)),
			Command::PushTransform(transform) => ffi::draw_push_transform(&transform.0),
			Command::PopClip | Command::PopTransform => ffi::draw_pop(),
			Command::PushOpacity(opacity) => ffi::draw_push_opacity(*opacity),
			Command::PopOpacity => ffi::draw_pop_opacity(),
		}
	}

	/// 文字と、下線や取り消し線を描く。
	fn draw_text(&self, run: &TextRun) {
		let style = &run.style;
		let color = pack(style.color);
		let font = self.fonts.id(&FontKey::new(style));
		let (x, y) = (run.origin.x, run.origin.y);

		ffi::draw_text(font, &run.text, x, y, color, style.letter_spacing);

		if !style.underline && !style.strikethrough {
			return;
		}

		let width = ffi::font_width(font, style.letter_spacing, &run.text);
		let thickness = (style.size / 16.0).max(1.0);
		let line = |top: f32| {
			let rect = Rect::new(x, top, width, thickness);

			ffi::draw_fill(&flatten(&rect.into()), color);
		};

		if style.underline {
			line(y + style.size * 0.1);
		}

		if style.strikethrough {
			line(y - style.size * 0.3);
		}
	}
}

impl Renderer for CanvasRenderer {
	/// 描画面の大きさを変える。中身は消える。
	fn resize(&mut self, width: u32, height: u32) {
		ffi::draw_resize(width, height);
	}

	/// 命令を順に描く。Canvas 2D は失敗を返さず、失われた描画面には何も描かない。
	fn render(&mut self, scene: &Scene) -> Result<(), RenderError> {
		ffi::draw_begin(scene.scale, pack(scene.background));

		for command in &scene.commands {
			self.draw(command);
		}

		Ok(())
	}

	/// ブラウザ側のキャッシュを捨てる。
	fn trim(&mut self) {
		ffi::draw_trim();
	}
}

/// 図形を単色かグラデーションで塗る。
fn draw_fill(shape: &RoundedRect, brush: &Brush) {
	let shape = flatten(shape);

	match brush {
		Brush::Solid(color) => ffi::draw_fill(&shape, pack(*color)),
		Brush::Linear { from, to, stops } => {
			let offsets: Vec<f32> = stops.iter().map(|stop| stop.0).collect();
			let colors: Vec<u32> = stops.iter().map(|stop| pack(stop.1)).collect();
			let line = [from.x, from.y, to.x, to.y];

			ffi::draw_gradient(&shape, &line, &offsets, &colors);
		}
	}
}

/// 角丸の四角形を数値の並びにする。
fn flatten(shape: &RoundedRect) -> Shape {
	let RoundedRect { rect, radii } = shape;
	let [a, b, c, d] = *radii;

	[rect.x, rect.y, rect.width, rect.height, a, b, c, d]
}

/// 色を 0xRRGGBBAA に詰める。
fn pack(color: Color) -> u32 {
	u32::from_be_bytes(color.to_rgba8())
}
