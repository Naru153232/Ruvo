//! 描画命令をCPUで画素にする。GPUやOSの描画機能を使わないので、どの環境でも同じ結果になる。
//!
//! 画素は、アルファを乗算済みのRGBA8を、左上から行の順に並べたもの。

mod shapes;

use std::collections::HashMap;
use std::sync::Arc;

use velix_platform::{Command, GlyphRun, ImageId, Scene};
use vello_cpu::color::{AlphaColor, Srgb};
use vello_cpu::kurbo::{Affine, Diagonal2};
use vello_cpu::peniko::{Blob, Fill, FontData, ImageAlphaType, ImageSampler};
use vello_cpu::{
	Glyph, Image, ImageSource, PixelMetadata, Pixmap, PixmapMut, RasterizerSettings, RenderContext,
	Resources, TargetInit,
};

use shapes::{affine, brush_paint, color, fit_image, path, quad_path, rect, shadow_path};

/// 描いた結果。次に描くまで使える。
#[derive(Debug, Clone, Copy)]
pub struct Frame<'a> {
	/// アルファを乗算済みのRGBA8。1行は `width * 4` バイト。
	pub pixels: &'a [u8],
	pub width: u32,
	pub height: u32,
}

/// 描画の作業領域と、読み込んだ画像。
pub struct CpuRenderer {
	context: RenderContext,
	resources: Resources,
	target: Pixmap,
	images: HashMap<ImageId, Arc<Pixmap>>,
}

impl Default for CpuRenderer {
	/// [`Self::new`] と同じ。
	fn default() -> Self {
		Self::new()
	}
}

impl CpuRenderer {
	/// 何も描いていない状態で始める。大きさは描くときに決まる。
	pub fn new() -> Self {
		Self {
			context: RenderContext::new(1, 1),
			resources: Resources::new(),
			target: Pixmap::new(1, 1),
			images: HashMap::new(),
		}
	}

	/// 画像を使えるようにする。画素はアルファを乗算済みのRGBA8。大きさが合わなければ使わない。
	pub fn set_image(&mut self, id: ImageId, width: u16, height: u16, pixels: &[u8]) -> bool {
		if pixels.len() != usize::from(width) * usize::from(height) * 4 {
			return false;
		}
		let metadata = PixelMetadata {
			may_have_transparency: pixels.as_chunks::<4>().0.iter().any(|pixel| pixel[3] < 255),
			alpha_type: ImageAlphaType::AlphaPremultiplied,
		};
		let pixmap = Pixmap::from_parts(pixels.to_vec(), width, height, metadata);
		self.images.insert(id, Arc::new(pixmap));
		true
	}

	/// 画像を手放す。
	pub fn remove_image(&mut self, id: ImageId) {
		self.images.remove(&id);
	}

	/// 作り直せるキャッシュを捨てる。
	pub fn trim(&mut self) {
		self.resources = Resources::new();
		self.context = RenderContext::new(1, 1);
		// 表示中の画像はホストが管理する。ここには前の画面の大きな領域を残さない。
		self.target = Pixmap::new(1, 1);
	}

	/// 論理寸法と倍率を画素数に変換する。面を準備するホストも同じ丸め方を使う。
	pub fn dimensions(scene: &Scene) -> (u16, u16) {
		let physical = |length: f32| ((length * scene.scale).round() as u16).max(1);
		(physical(scene.size.width), physical(scene.size.height))
	}

	/// 描画命令を実行し、ホストが選んだ出力面に転送する準備を整える。
	fn prepare(&mut self, scene: &Scene, width: u16, height: u16) -> RasterizerSettings {
		if (self.context.width(), self.context.height()) != (width, height) {
			self.context = RenderContext::new(width, height);
		}
		self.context.reset();
		let base = Affine::scale(scene.scale.into());
		let mut transforms = vec![base];
		self.context.set_transform(base);
		for command in &scene.commands {
			self.command(command, &mut transforms);
		}
		self.context.flush();
		RasterizerSettings {
			target_init: TargetInit::Clear(color(scene.background)),
			..RasterizerSettings::default()
		}
	}

	/// ホストの所有する RGBA8 領域へ直接描く。大きさが合わなければ書き込まない。
	pub fn draw_into(&mut self, scene: &Scene, pixels: &mut [u8]) -> bool {
		let (width, height) = Self::dimensions(scene);
		let expected = u64::from(width) * u64::from(height) * 4;
		if pixels.len() as u64 != expected {
			return false;
		}
		let Some(target) = PixmapMut::new(width, height, pixels) else {
			return false;
		};
		let settings = self.prepare(scene, width, height);
		self.context
			.render_with(target, &mut self.resources, settings);
		true
	}

	/// 再利用する内部バッファに描く。直前の描画が外部の面の場合にも寸法を確認する。
	pub fn draw(&mut self, scene: &Scene) -> Frame<'_> {
		let (width, height) = Self::dimensions(scene);
		if (self.target.width(), self.target.height()) != (width, height) {
			self.target = Pixmap::new(width, height);
		}
		let settings = self.prepare(scene, width, height);
		self.context
			.render_with(&mut self.target, &mut self.resources, settings);
		Frame {
			pixels: self.target.data_as_u8_slice(),
			width: width.into(),
			height: height.into(),
		}
	}

	/// 命令を1つ描く。
	fn command(&mut self, command: &Command, transforms: &mut Vec<Affine>) {
		let context = &mut self.context;
		match command {
			Command::Fill { shape, brush } => {
				context.set_paint(brush_paint(brush));
				match shape.radii == [0.0; 4] {
					true => context.fill_rect(&rect(shape.rect)),
					false => context.fill_path(&path(shape)),
				}
			}
			Command::Ring {
				outer,
				inner,
				color: paint,
			} => {
				let mut ring = path(outer);
				ring.extend(path(inner));
				self.fill_even_odd(&ring, color(*paint));
			}
			Command::Quad {
				points,
				color: paint,
			} => {
				context.set_paint(color(*paint));
				context.fill_path(&quad_path(points));
			}
			Command::Shadow {
				shape,
				blur,
				color: paint,
				cutout,
			} => {
				let deviation = blur / 2.0;
				let area = shadow_path(shape, deviation, cutout.as_ref());
				let radius = shape.radii.into_iter().fold(0.0, f32::max);
				context.set_paint(color(*paint));
				context.set_fill_rule(Fill::EvenOdd);
				context.fill_blurred_rounded_rect_in(
					&area,
					&rect(shape.rect),
					radius,
					deviation.max(0.01),
					false,
				);
				context.set_fill_rule(Fill::NonZero);
			}
			Command::Glyphs(run) => self.glyphs(run, transforms),
			// 文字列のままの命令は、字形を持たないTextSystemだけが作る。
			Command::Text(_) => {}
			Command::Image {
				id,
				rect: target,
				clip,
			} => {
				if let Some(image) = self.images.get(id) {
					let fit = fit_image(*target, image.width(), image.height());
					context.set_paint(Image {
						image: ImageSource::Pixmap(image.clone()),
						sampler: ImageSampler::default(),
					});
					context.set_paint_transform(fit);
					context.push_clip_path(&path(clip));
					context.fill_rect(&rect(*target));
					context.pop_clip();
					context.reset_paint_transform();
				}
			}
			Command::PushClip(shape) => match shape.radii == [0.0; 4] {
				true => context.push_clip_rect(&rect(shape.rect)),
				false => context.push_clip_path(&path(shape)),
			},
			Command::PopClip => context.pop_clip(),
			Command::PushOpacity(opacity) => context.push_opacity_layer(*opacity),
			Command::PopOpacity => context.pop_layer(),
			Command::PushTransform(transform) => {
				let last = transforms.last().copied().unwrap_or_default();
				transforms.push(last * affine(transform));
				self.apply(transforms);
			}
			Command::PopTransform => {
				transforms.pop();
				self.apply(transforms);
			}
		}
	}

	/// 一番内側の変形を使う。
	fn apply(&mut self, transforms: &[Affine]) {
		let last = transforms.last().copied().unwrap_or_default();
		self.context.set_transform(last);
	}

	/// 重なった部分を抜いて塗る。
	fn fill_even_odd(&mut self, path: &vello_cpu::kurbo::BezPath, color: AlphaColor<Srgb>) {
		self.context.set_paint(color);
		self.context.set_fill_rule(Fill::EvenOdd);
		self.context.fill_path(path);
		self.context.set_fill_rule(Fill::NonZero);
	}

	/// 字形を描く。
	fn glyphs(&mut self, run: &GlyphRun, transforms: &[Affine]) {
		let last = transforms.last().copied().unwrap_or_default();
		let [scale, skew_y, skew_x, scale_y, _, shift] = last.as_coeffs();
		let upright = skew_x == 0.0 && skew_y == 0.0 && scale == scale_y;
		// 傾いていなければ、基線を物理ピクセルに合わせて横線をくっきりさせる。
		let snap = |y: f32| match upright {
			true => (((f64::from(y) * scale_y + shift).round() - shift) / scale_y) as f32,
			false => y,
		};
		let glyphs = run.glyphs.iter().map(|glyph| Glyph {
			id: glyph.id,
			x: glyph.x,
			y: snap(glyph.y),
		});
		let bytes = Blob::from_raw_parts(run.font.bytes.clone(), run.font.id);
		let font = FontData::new(bytes, run.font.index);
		self.context.set_paint(color(run.color));
		let mut builder = self
			.context
			.glyph_run(&mut self.resources, &font)
			.font_size(run.font_size)
			.hint(false)
			.normalized_coords(&run.coords);
		if run.skew != 0.0 {
			let slope = f64::from(run.skew).to_radians().tan();
			// 正の角度は時計回り。yは下向きなので、上側を右へ寄せるには符号を反転する。
			builder = builder.glyph_transform(Affine::skew(-slope, 0.0));
		}
		if run.embolden {
			// ブラウザの合成太字とほぼ同じ太さにする。
			let amount = f64::from(run.font_size) / 36.0;
			let amount = Diagonal2::new(amount, amount);
			builder = builder.font_embolden(glifo::FontEmbolden::new(amount));
		}
		// 字形のない文字は空白になるだけなので、画面全体は止めない。
		let _ = builder.fill_glyphs(glyphs);
	}
}
