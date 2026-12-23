//! 画像ファイルを、描画に使う画素へ展開する。
//!
//! 主な機能
//! - AppKit が読める形式の展開と、sRGB の乗算済み RGBA8 への変換

use std::ffi::c_void;

use objc2_app_kit::NSBitmapImageRep;
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::{
	CGBitmapContextCreate, CGColorSpace, CGContext, CGImage, CGImageAlphaInfo,
	CGInterpolationQuality, kCGColorSpaceSRGB,
};
use objc2_foundation::NSData;
use velix_platform::Size;
use velix_shell_macos::picture::fit;

/// 展開した画像。
pub struct Picture {
	pub width: u16,
	pub height: u16,
	/// RGBA8（アルファ乗算済み）の画素。
	pub pixels: Vec<u8>,
	/// 縮める前の大きさ。配置にはこちらを使う。
	pub size: Size,
}

/// ファイルの中身を展開する。読めない形式なら `None`。
pub fn decode(data: &[u8]) -> Option<Picture> {
	let image = NSBitmapImageRep::imageRepWithData(&NSData::with_bytes(data))?.CGImage()?;
	let size = (CGImage::width(Some(&image)), CGImage::height(Some(&image)));
	let (width, height) = fit(size.0, size.1)?;
	let row = usize::from(width) * 4;
	let mut pixels = vec![0u8; row * usize::from(height)];
	// SAFETY: 定数の参照は CoreGraphics が用意し、変更されない。
	let space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))?;
	// SAFETY: pixels は row × height バイトあり、描画先の context より長く生きる。描き終えて
	// context を破棄するまで、ほかからは読み書きしない。
	let context = unsafe {
		CGBitmapContextCreate(
			pixels.as_mut_ptr().cast::<c_void>(),
			width.into(),
			height.into(),
			8,
			row,
			Some(&space),
			CGImageAlphaInfo::PremultipliedLast.0,
		)
	}?;
	let target = CGRect::new(CGPoint::ZERO, CGSize::new(width.into(), height.into()));

	CGContext::set_interpolation_quality(Some(&context), CGInterpolationQuality::High);
	CGContext::draw_image(Some(&context), target, Some(&image));
	drop(context);
	Some(Picture {
		width,
		height,
		pixels,
		size: Size {
			width: size.0 as f32,
			height: size.1 as f32,
		},
	})
}
