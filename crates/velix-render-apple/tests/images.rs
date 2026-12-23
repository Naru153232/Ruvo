//! Apple の画像が元のシーンや一時領域を手放した後も固有の画素を保持することを確認する。
#![cfg(any(target_os = "macos", target_os = "ios"))]

use objc2_core_graphics::{CGDataProvider, CGImage};
use velix_platform::{Color, Scene, Size};
use velix_render_apple::image;
use velix_render_cpu::CpuRenderer;

/// Core Graphics が画像の参照を保っている間に画素を読み返す。
fn pixels(image: &CGImage) -> Vec<u8> {
	let provider = CGImage::data_provider(Some(image)).unwrap();

	CGDataProvider::data(Some(&provider)).unwrap().to_vec()
}

/// 同じ描画器で二つの画像を作り、描画器を破棄した後に両方の画素を検証する。
#[test]
fn retained_images_do_not_share_mutable_storage() {
	let (white, black) = {
		let mut renderer = CpuRenderer::new();
		let mut scene = Scene {
			size: Size {
				width: 2.0,
				height: 1.0,
			},
			scale: 2.0,
			background: Color::WHITE,
			commands: Vec::new(),
		};
		let first = image(&mut renderer, &scene).unwrap();

		scene.background = Color::BLACK;
		let second = image(&mut renderer, &scene).unwrap();

		(first, second)
	};

	assert_eq!(CGImage::width(Some(&white)), 4);
	assert_eq!(CGImage::height(Some(&white)), 2);
	assert_eq!(CGImage::bytes_per_row(Some(&white)), 16);
	assert_eq!(pixels(&white), vec![255; 32]);
	assert_eq!(pixels(&black), [0, 0, 0, 255].repeat(8));
}
