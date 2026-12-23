//! 画像ファイルを、描画で使う画素にする。
//!
//! 主な機能
//! - PNG、JPEG、HEIC など、OS が対応する形式の読み込み
//! - 写真の向きの補正
//! - 画面を止めないための、別スレッドでの展開
//! - アルファ乗算済みの RGBA8 への変換

use std::ffi::c_void;
use std::sync::Arc;

use dispatch2::{
	DispatchQoS, DispatchQueue, DispatchQueueAttr, GlobalQueueIdentifier, MainThreadBound,
};
use objc2::rc::{Weak, autoreleasepool};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, Message};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::{
	CGBitmapContextCreate, CGColorSpace, CGContext, CGImageAlphaInfo, kCGColorSpaceSRGB,
};
use objc2_foundation::NSData;
use objc2_ui_kit::{UIGraphicsPopContext, UIGraphicsPushContext, UIImage};
use velix_platform::{ImageId, Size};

use super::controller::RootController;

/// 画素数の上限。これより大きいと、展開しただけで約200MBになる。
const MAX_PIXELS: usize = 50_000_000;

/// 展開した画像。画素は sRGB、アルファ乗算済みの RGBA8 で、上の行から並ぶ。
pub struct Picture {
	pub width: u16,
	pub height: u16,
	pub pixels: Vec<u8>,
}

impl Picture {
	/// 大きさを返す。
	pub fn size(&self) -> Size {
		Size {
			width: self.width.into(),
			height: self.height.into(),
		}
	}

	/// ファイルの中身を展開する。
	pub fn decode(data: &[u8]) -> Result<Self, String> {
		let image =
			UIImage::imageWithData(&NSData::with_bytes(data)).ok_or("画像の形式を読めません")?;
		// SAFETY: 引数のないプロパティを読むだけである。UIImage はどのスレッドからも読める。
		let size = unsafe { image.size() };
		let side = |length: f64| {
			let side = length.round();

			(side >= 1.0 && side <= f64::from(u16::MAX)).then_some(side as u16)
		};
		let (Some(width), Some(height)) = (side(size.width), side(size.height)) else {
			return Err("画像の大きさが範囲の外です".into());
		};
		let count = usize::from(width) * usize::from(height);

		if count > MAX_PIXELS {
			return Err("画像が大きすぎます".into());
		}

		let mut pixels = vec![0; count * 4];

		draw(&image, &mut pixels, width, height)?;
		Ok(Self {
			width,
			height,
			pixels,
		})
	}
}

/// 画像を画素の並びに描く。UIImage に描かせるので、写真の向きも正しくなる。
pub(super) fn draw(
	image: &UIImage,
	pixels: &mut [u8],
	width: u16,
	height: u16,
) -> Result<(), String> {
	// SAFETY: 定数の参照は CoreGraphics が用意し、変更されない。
	let space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }));
	let (columns, rows) = (usize::from(width), usize::from(height));

	assert_eq!(pixels.len(), columns * rows * 4);
	// SAFETY: 渡す領域の大きさは上で確かめた。context はこの関数の中で解放され、
	// pixels より長く残らない。
	let context = unsafe {
		CGBitmapContextCreate(
			pixels.as_mut_ptr().cast::<c_void>(),
			columns,
			rows,
			8,
			columns * 4,
			space.as_deref(),
			CGImageAlphaInfo::PremultipliedLast.0,
		)
	}
	.ok_or("画像を展開できません")?;
	let (width, height) = (f64::from(width), f64::from(height));

	// CoreGraphics は下が原点、UIKit は上が原点なので、上下を入れ替える。
	CGContext::translate_ctm(Some(&context), 0.0, height);
	CGContext::scale_ctm(Some(&context), 1.0, -1.0);
	let rect = CGRect::new(CGPoint::ZERO, CGSize::new(width, height));

	// SAFETY: 有効な context を積み、描いた直後に必ず降ろす。積む先はスレッドごとに分かれ、
	// UIKit はこの2つの関数を、メイン以外のスレッドからも呼べると定めている。
	unsafe { UIGraphicsPushContext(&context) };
	image.drawInRect(rect);
	// SAFETY: 直前に積んだものを降ろす。
	unsafe { UIGraphicsPopContext() };
	Ok(())
}

impl RootController {
	/// 画像を別のスレッドで1枚ずつ展開し、できたものから描画側に渡す。
	pub fn decode_images(&self, images: Vec<(ImageId, Vec<u8>)>) {
		if images.is_empty() {
			return;
		}

		// 大きな画像のメモリが重ならないよう、依頼が続いても順に処理する。
		let queue = self.ivars().decoder.get_or_init(|| {
			let quality = GlobalQueueIdentifier::QualityOfService(DispatchQoS::UserInitiated);
			let target = DispatchQueue::global_queue(quality);

			DispatchQueue::new_with_target(
				"dev.velix.images",
				DispatchQueueAttr::SERIAL,
				Some(&target),
			)
		});
		// 別スレッドには弱参照だけを渡し、使うのも解放するのもメインスレッドに限る。
		let controller = Weak::from_retained(&self.retain());
		let controller = Arc::new(MainThreadBound::new(controller, self.mtm()));

		queue.exec_async(move || {
			for (id, data) in images {
				// 途中で作られる大きなオブジェクトを、次の画像の前に解放する。
				let result = autoreleasepool(|_| Picture::decode(&data));
				let controller = controller.clone();

				DispatchQueue::main().exec_async(move || {
					let mtm = MainThreadMarker::new().expect("メインキューの処理");

					if let Some(controller) = controller.get(mtm).load() {
						controller.image_decoded(id, result);
					}
				});
			}
		});
	}

	/// 非同期の結果を独立した関数から渡し、drive の型を再帰的に展開しない。
	fn image_decoded(&self, id: ImageId, result: Result<Picture, String>) {
		self.drive(|host| host.image_decoded(id, result));
	}
}
