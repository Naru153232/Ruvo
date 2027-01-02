//! macOS と iOS で共用する表示処理。Core Graphics に渡す領域に直接描画する。
//! 描き終えた画素は、画像が解放されるまで変更しない。解放の通知を受けた領域だけを次の描画で使う。
//! 部分再描画が有効なら、描画器は次の画面で変わらない部分をそこから写す。無効ならすぐに手放す。
#![cfg(any(target_os = "macos", target_os = "ios"))]

mod overlays;
mod pool;
pub use overlays::overlays;

use std::ffi::c_void;
use std::ptr::{self, NonNull};
use std::sync::Arc;

use objc2_core_foundation::CFRetained;
use objc2_core_graphics::{
	CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage, CGImageAlphaInfo,
	kCGColorSpaceSRGB,
};
use objc2_quartz_core::{CALayer, CATransaction};
use ruvo_platform::Scene;
use ruvo_render_cpu::CpuRenderer;

use pool::Surface;

/// メインスレッドでレイヤーの画像を差し替える。OS の既定のフェードは付けない。
pub fn present(layer: &CALayer, image: &CGImage) {
	CATransaction::begin();
	CATransaction::setDisableActions(true);
	// SAFETY: メインスレッド上のレイヤーは contents に指定した CGImage の参照を保持する。
	unsafe { layer.setContents(Some(image.as_ref())) };
	CATransaction::commit();
}

/// この値を手放すまでのレイヤーの変更を、1回の画面の更新にまとめる。動きは付けない。
pub fn batch() -> Batch {
	CATransaction::begin();
	CATransaction::setDisableActions(true);
	Batch
}

/// [`batch`] と同じだが、暗黙の動きは止めない。OS の部品の動きも一緒にまとめるときに使う。
pub fn together() -> Batch {
	CATransaction::begin();
	Batch
}

/// [`batch`] の終わりで変更を反映する。
pub struct Batch;

impl Drop for Batch {
	/// まとめた変更を反映する。
	fn drop(&mut self) {
		CATransaction::commit();
	}
}

/// 使い回すために残した領域を手放す。メモリを空けるときと、背面に移るときに呼ぶ。
///
/// 表示中の画像は変わらない。その領域は、OS が画像を解放したときに残さず手放す。
pub fn trim() {
	pool::clear();
}

/// 描き終えて、以後変更しない画素。画像と同じ領域を指すので、画面1枚分を余分に使わない。
struct Drawn(Arc<Surface>);

impl AsRef<[u8]> for Drawn {
	/// 画素を読み取り専用で貸す。
	fn as_ref(&self) -> &[u8] {
		self.0.pixels()
	}
}

/// Core Graphics が画素を読み終えたときに、画像が持っていた参照を手放す。
///
/// 最後の参照なら、領域は次の描画で使えるようになる。どのスレッドからでも呼ばれる。
///
/// # Safety
///
/// `info` は [`provider`] が `Arc::into_raw` で渡した値で、プロバイダーごとに一度だけ呼ぶこと。
unsafe extern "C-unwind" fn release(info: *mut c_void, _data: NonNull<c_void>, _size: usize) {
	// SAFETY: 呼び出し元の約束により、渡した参照 1 つ分をここで一度だけ引き取る。
	// Surface は Send + Sync なので、解放するスレッドは問わない。
	drop(unsafe { Arc::from_raw(info.cast_const().cast::<Surface>()) });
}

/// 画素を写さずに読ませる。解放の通知が届くまで、プロバイダーが領域への参照を 1 つ持つ。
fn provider(surface: &Arc<Surface>) -> Option<CFRetained<CGDataProvider>> {
	let pixels = surface.pixels();
	let (data, len) = (pixels.as_ptr(), pixels.len());
	let info = Arc::into_raw(Arc::clone(surface));

	// SAFETY: data は len バイトの初期化済みの領域を指す。info の参照が release まで領域を保ち、
	// 共有後は誰も書き込まない。release は info を一度だけ引き取る。
	// 作成に失敗したときは release が呼ばれたかを確かめられないので、二重に解放しないよう
	// 参照を残す。領域は失われるが、置き場には戻らず上書きもされない。
	unsafe { CGDataProvider::with_data(info.cast_mut().cast(), data.cast(), len, Some(release)) }
}

/// 表示用の領域に描く。画像の参照がすべて解放されるまで、次の描画で上書きしない。
pub fn image(renderer: &mut CpuRenderer, scene: &Scene) -> Option<CFRetained<CGImage>> {
	let (width, height) = CpuRenderer::dimensions(scene);
	let (width, height) = (usize::from(width), usize::from(height));
	let row = width.checked_mul(4)?;
	let len = row.checked_mul(height)?;
	let mut surface = Surface::new(len)?;

	// 使い回した領域には前の画素が残るが、描画器は必ず全体を書き換える。
	if !renderer.draw_into(scene, surface.pixels_mut()) {
		return None;
	}

	// ここからは画素を変更しない。画像、プロバイダー、領域の順に参照を保持する。
	let surface = Arc::new(surface);
	let provider = provider(&surface)?;

	renderer.keep(Box::new(Drawn(surface)));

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
