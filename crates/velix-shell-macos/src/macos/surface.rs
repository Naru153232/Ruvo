//! 描いた画素を画面に出す形にする。
//!
//! 主な機能
//! - CPU 描画の結果を Core Graphics が保持できる画像へ変換する
//! - CALayer の表示内容の差し替え

use std::ptr;

use objc2_core_foundation::{CFData, CFRetained};
use objc2_core_graphics::{
	CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage, CGImageAlphaInfo,
	kCGColorSpaceSRGB,
};
use objc2_quartz_core::{CALayer, CATransaction};

/// 画像をレイヤーに表示する。
pub fn present(layer: &CALayer, image: &CGImage) {
	// レイヤーの差し替えには既定でフェードが付くため、止める。
	CATransaction::begin();
	CATransaction::setDisableActions(true);
	// SAFETY: contents には CGImage を渡せる。レイヤーが参照を保持する。
	unsafe { layer.setContents(Some(image.as_ref())) };
	CATransaction::commit();
}

/// Core Graphics が参照を保持できるバッファで画像を作る。
pub fn image(pixels: &[u8], width: u32, height: u32) -> Option<CFRetained<CGImage>> {
	let (width, height) = (width as usize, height as usize);
	let row = width.checked_mul(4)?;
	if width == 0 || height == 0 || pixels.len() != row.checked_mul(height)? {
		return None;
	}
	// Renderer は次のフレームで画素を書き換えるため、レイヤー用のデータに複製する。
	let data = CFData::from_bytes(pixels);
	let provider = CGDataProvider::with_cf_data(Some(&data))?;
	// SAFETY: 定数の参照は CoreGraphics が用意し、変更されない。
	let space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))?;
	let info = CGBitmapInfo(CGImageAlphaInfo::PremultipliedLast.0);
	// SAFETY: decode は null でよい。画素の大きさと並びは上で確かめたものと一致する。
	unsafe {
		CGImage::new(
			width,
			height,
			8,
			32,
			row,
			Some(&space),
			info,
			Some(&provider),
			ptr::null(),
			false,
			CGColorRenderingIntent::RenderingIntentDefault,
		)
	}
}
