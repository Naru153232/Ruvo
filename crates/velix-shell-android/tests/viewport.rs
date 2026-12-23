//! ウィンドウの状態から Viewport への変換を確認する。

use velix_platform::{ColorScheme, Insets};
use velix_shell_android::viewport::WindowMetrics;

/// 420dpi の端末の、隠れる部分のない画面を返す。
fn metrics() -> WindowMetrics {
	WindowMetrics {
		width: 1080.0,
		height: 2400.0,
		density: 2.5,
		bars: [0.0; 4],
		ime_bottom: 0.0,
		dark: false,
		reduced_motion: false,
		font_scale: 1.0,
		high_contrast: false,
		fold: None,
	}
}

/// 物理ピクセルを倍率で割り、バーの幅を正しい辺に入れる。
#[test]
fn converts_to_logical_pixels() {
	let viewport = WindowMetrics {
		bars: [10.0, 100.0, 20.0, 60.0],
		ime_bottom: 1000.0,
		dark: true,
		..metrics()
	}
	.viewport()
	.unwrap();

	assert_eq!((viewport.width, viewport.height), (432.0, 960.0));
	assert_eq!(viewport.scale, 2.5);
	assert_eq!(
		viewport.safe_area,
		Insets {
			left: 4.0,
			top: 40.0,
			right: 8.0,
			bottom: 24.0
		}
	);
	assert_eq!(viewport.keyboard_height, 400.0);
	assert_eq!(viewport.color_scheme, ColorScheme::Dark);
}

/// 大きさが決まる前と、異常な値では作らない。
#[test]
fn waits_for_a_size() {
	assert!(
		WindowMetrics {
			width: 0.0,
			..metrics()
		}
		.viewport()
		.is_none()
	);
	assert!(
		WindowMetrics {
			density: 0.0,
			..metrics()
		}
		.viewport()
		.is_none()
	);
	assert!(
		WindowMetrics {
			height: f32::NAN,
			..metrics()
		}
		.viewport()
		.is_none()
	);
}

/// キーボードの高さは画面の高さを超えない。
#[test]
fn clamps_the_keyboard() {
	let viewport = WindowMetrics {
		ime_bottom: 9000.0,
		..metrics()
	}
	.viewport();

	assert_eq!(viewport.unwrap().keyboard_height, 960.0);
}
