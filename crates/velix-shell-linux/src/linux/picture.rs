//! アプリに含まれる画像を展開する。
//!
//! 主な機能
//! - PNG、JPEG、GIF、WebP の1枚目の読み込みと、写真の向きの反映
//! - 大きすぎる画像の縮小

use std::io::Cursor;

use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageReader, ImageResult};
use velix_desktop::{Picture, fit};
use velix_platform::Size;

/// 画像を展開する。読めない形式なら `None`。
pub fn decode(data: &[u8]) -> Option<Picture> {
	let image = match read(data) {
		Ok(image) => image,
		Err(error) => {
			eprintln!("[warn] 画像を展開できません: {error}");
			return None;
		}
	};
	let size = Size {
		width: image.width() as f32,
		height: image.height() as f32,
	};
	let (width, height) = fit(image.width(), image.height())?;
	let image = if (u32::from(width), u32::from(height)) == (image.width(), image.height()) {
		image
	} else {
		image.resize_exact(width.into(), height.into(), FilterType::Triangle)
	};
	let mut pixels = image.into_rgba8().into_raw();

	premultiply(&mut pixels);

	Some(Picture {
		width,
		height,
		pixels,
		size,
	})
}

/// 形式を中身から判定して読み、写真に記録された向きに直す。
fn read(data: &[u8]) -> ImageResult<DynamicImage> {
	let mut decoder = ImageReader::new(Cursor::new(data))
		.with_guessed_format()?
		.into_decoder()?;
	let orientation = decoder.orientation()?;
	let mut image = DynamicImage::from_decoder(decoder)?;

	image.apply_orientation(orientation);
	Ok(image)
}

/// 色にアルファを掛ける。
fn premultiply(pixels: &mut [u8]) {
	for pixel in pixels.as_chunks_mut::<4>().0 {
		let alpha = u16::from(pixel[3]);

		if alpha == 255 {
			continue;
		}

		for channel in &mut pixel[..3] {
			*channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
		}
	}
}
