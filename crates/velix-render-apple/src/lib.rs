//! macOS と iOS で共用する表示処理。Core Graphics 用の領域に直接描画する。
//! 描き終えた画素は以後変更せず、画像を保持しているレイヤーに寿命を委ねる。
#![cfg(any(target_os = "macos", target_os = "ios"))]

use std::ptr;

use objc2_core_foundation::{CFMutableData, CFRetained};
use objc2_core_graphics::{
	CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage, CGImageAlphaInfo,
	kCGColorSpaceSRGB,
};
use objc2_quartz_core::{CALayer, CATransaction};
use velix_platform::Scene;
use velix_render_cpu::CpuRenderer;

/// メインスレッドでレイヤーの画像を差し替える。OS の既定のフェードは付けない。
pub fn present(layer: &CALayer, image: &CGImage) {
	CATransaction::begin();
	CATransaction::setDisableActions(true);
	// SAFETY: メインスレッド上のレイヤーは contents に指定した CGImage の参照を保持する。
	unsafe { layer.setContents(Some(image.as_ref())) };
	CATransaction::commit();
}

/// 表示用の画素バッファに描く。レイヤーの参照が解放されるまで次の描画で上書きしない。
pub fn image(renderer: &mut CpuRenderer, scene: &Scene) -> Option<CFRetained<CGImage>> {
	let (width, height) = CpuRenderer::dimensions(scene);
	let (width, height) = (usize::from(width), usize::from(height));
	let row = width.checked_mul(4)?;
	let len = row.checked_mul(height)?;
	let capacity = isize::try_from(len).ok()?;
	let data = CFMutableData::new(None, capacity)?;
	CFMutableData::set_length(Some(&data), capacity);
	let bytes = CFMutableData::mutable_byte_ptr(Some(&data));
	if bytes.is_null() || data.length() != capacity {
		return None;
	}
	// SAFETY: このスレッドで新規作成した data が初期化済みの len バイトを単独で所有する。
	// 描画中に長さを変えず、他へ渡さない。可変借用は draw_into の呼び出しで終わる。
	let pixels = unsafe { std::slice::from_raw_parts_mut(bytes, len) };
	if !renderer.draw_into(scene, pixels) {
		return None;
	}

	// ここからはデータを変更しない。画像とプロバイダーが順に参照を保持する。
	let provider = CGDataProvider::with_cf_data(Some(&data))?;
	// SAFETY: システムが提供する色空間名の定数で、プロセスの寿命中に解放されない。
	let space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))?;
	let info = CGBitmapInfo(CGImageAlphaInfo::PremultipliedLast.0);
	// SAFETY: 行の長さとデータ量は上で照合し、乗算済み RGBA8 で描いた。decode は不要。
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
