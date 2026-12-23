//! 描いた画素を画面に出す。
//!
//! 主な機能
//! - 画素を CGImage へ渡す
//! - CALayer の表示内容の差し替え

use std::ffi::c_void;
use std::ptr;

use objc2_core_foundation::CFRetained;
use objc2_core_graphics::{
	CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage, CGImageAlphaInfo,
	kCGColorSpaceSRGB,
};
use objc2_quartz_core::{CALayer, CATransaction};

/// RGBA8（アルファ乗算済み）の画素をレイヤーに表示する。作れなければ false を返す。
pub fn present(layer: &CALayer, pixels: &[u8], width: u32, height: u32) -> bool {
	let Some(image) = image(pixels.to_vec(), width as usize, height as usize) else {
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

/// 画素の所有権を渡して画像を作る。
fn image(pixels: Vec<u8>, width: usize, height: usize) -> Option<CFRetained<CGImage>> {
	let row = width.checked_mul(4)?;
	if width == 0 || height == 0 || pixels.len() != row.checked_mul(height)? {
		return None;
	}
	let pixels = Box::new(pixels);
	let (data, size) = (pixels.as_ptr().cast::<c_void>(), pixels.len());
	let owner = Box::into_raw(pixels);
	// SAFETY: data は owner が解放されるまで有効で、以後は書き換えない。owner は
	// release_pixels が一度だけ解放する。Vec<u8> はどのスレッドで解放してもよい。
	let provider =
		unsafe { CGDataProvider::with_data(owner.cast(), data, size, Some(release_pixels)) }?;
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

/// CoreGraphics が画像を使い終えたときに画素を解放する。
///
/// # Safety
///
/// `owner` は [`image`] が作った `Box<Vec<u8>>` で、呼ばれるのは一度だけであること。
unsafe extern "C-unwind" fn release_pixels(
	owner: *mut c_void,
	_data: ptr::NonNull<c_void>,
	_size: usize,
) {
	// SAFETY: 呼び出し条件のとおり、まだ解放されていない Box を引き取る。
	drop(unsafe { Box::from_raw(owner.cast::<Vec<u8>>()) });
}
