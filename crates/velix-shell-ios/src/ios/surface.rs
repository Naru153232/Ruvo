//! 描いた画素を画面に出す。
//!
//! 主な機能
//! - 再利用される描画バッファから CGImage 用に画素を一度だけコピーする
//! - CALayer の表示内容の差し替え

use std::ptr;

use objc2_core_foundation::{CFData, CFRetained};
use objc2_core_graphics::{
	CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage, CGImageAlphaInfo,
	kCGColorSpaceSRGB,
};
use objc2_quartz_core::{CALayer, CATransaction};

/// RGBA8（アルファ乗算済み）の画素をレイヤーに表示する。作れなければ false を返す。
pub fn present(layer: &CALayer, pixels: &[u8], width: u32, height: u32) -> bool {
	let Some(image) = image(pixels, width as usize, height as usize) else {
		return false;
	};
	// レイヤーの差し替えには既定でフェードが付くため、止める。
	CATransaction::begin();
	CATransaction::setDisableActions(true);
	// SAFETY: contents には CGImage を渡せる。レイヤーが参照を保持する。
	unsafe { layer.setContents(Some(image.as_ref())) };
	CATransaction::commit();
	true
}

/// Core Graphics が参照を保持できるバッファで画像を作る。
fn image(pixels: &[u8], width: usize, height: usize) -> Option<CFRetained<CGImage>> {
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
