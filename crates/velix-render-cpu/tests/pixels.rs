//! 描いた画素を確認する。

use velix_platform::*;
use velix_render_cpu::CpuRenderer;
use velix_text_parley::ParleyText;

/// 10x10の白い画面に命令を描き、画素を読む関数を返す。
fn draw(scale: f32, commands: Vec<Command>) -> impl Fn(u32, u32) -> [u8; 4] {
	let mut renderer = CpuRenderer::new();

	assert!(renderer.set_image(7, 2, 1, &[255, 0, 0, 255, 0, 0, 255, 255]));
	let scene = Scene {
		size: Size {
			width: 10.0,
			height: 10.0,
		},
		scale,
		background: Color::WHITE,
		commands,
	};
	let frame = renderer.draw(&scene);
	let (pixels, width) = (frame.pixels.to_vec(), frame.width);

	move |x, y| {
		let at = ((y * width + x) * 4) as usize;

		pixels[at..at + 4].try_into().unwrap()
	}
}

const WHITE: [u8; 4] = [255; 4];
const BLACK: [u8; 4] = [0, 0, 0, 255];

/// メモリ解放後の最小画面でも、画素数と色が一致し、次の拡大にも追従する。
#[test]
fn trim_then_draw_a_single_pixel() {
	let mut renderer = CpuRenderer::new();
	let mut scene = Scene {
		size: Size {
			width: 32.0,
			height: 24.0,
		},
		scale: 1.0,
		background: Color::WHITE,
		commands: Vec::new(),
	};

	assert_eq!(renderer.draw(&scene).pixels.len(), 32 * 24 * 4);
	renderer.trim();
	scene.size = Size {
		width: 1.0,
		height: 1.0,
	};
	scene.background = Color::BLACK;
	let frame = renderer.draw(&scene);

	assert_eq!((frame.width, frame.height), (1, 1));
	assert_eq!(frame.pixels.len(), 4);
	assert_eq!(frame.pixels, BLACK);
	scene.scale = 2.0;
	assert_eq!(renderer.draw(&scene).pixels.len(), 16);
}

/// 黒い四角形を作る。
fn black(x: f32, y: f32, width: f32, height: f32) -> Command {
	Command::Fill {
		shape: Rect::new(x, y, width, height).into(),
		brush: Brush::Solid(Color::BLACK),
	}
}

/// 外部の描画先に切り替えたときも倍率と色を保ち、誤った長さの出力を拒否する。
#[test]
fn external_pixels_match_and_switch_back() {
	let mut renderer = CpuRenderer::new();
	let mut scene = Scene {
		size: Size {
			width: 2.5,
			height: 1.5,
		},
		scale: 2.0,
		background: Color::WHITE,
		commands: vec![black(0.0, 0.0, 1.0, 1.0)],
	};

	assert_eq!(CpuRenderer::dimensions(&scene), (5, 3));
	let mut target = [42; 60];

	assert!(!renderer.draw_into(&scene, &mut target[..59]));
	assert_eq!(target, [42; 60]);
	assert!(renderer.draw_into(&scene, &mut target));
	assert_eq!(target[..4], BLACK);
	assert_eq!(target[56..], WHITE);
	assert_eq!(renderer.draw(&scene).pixels, target);
	scene.scale = 1.0;
	renderer.trim();
	let mut smaller = [0; 24];

	assert!(renderer.draw_into(&scene, &mut smaller));
	assert_eq!(renderer.draw(&scene).pixels, smaller);
}

/// 倍率、切り抜き、変形、不透明度の重なりを確認する。
#[test]
fn state_commands_nest() {
	let pixel = draw(
		2.0,
		vec![
			Command::PushClip(Rect::new(0.0, 0.0, 5.0, 10.0).into()),
			Command::PushTransform(Transform::translate(2.0, 0.0)),
			Command::PushOpacity(0.5),
			black(0.0, 0.0, 10.0, 2.0),
			Command::PopOpacity,
			Command::PopTransform,
			Command::PopClip,
			black(8.0, 8.0, 2.0, 2.0),
		],
	);

	assert_eq!(pixel(3, 1), WHITE);
	assert!((127..=128).contains(&pixel(4, 1)[0]), "{:?}", pixel(4, 1));
	assert_eq!(pixel(10, 1), WHITE);
	assert_eq!(pixel(16, 16), BLACK);
	assert_eq!(pixel(15, 16), WHITE);
}

/// 枠線の内側と、影を描かない部分が塗られないことを確認する。
#[test]
fn holes_stay_empty() {
	let square = |inset: f32| -> RoundedRect {
		Rect::new(inset, inset, 10.0 - inset * 2.0, 10.0 - inset * 2.0).into()
	};
	let ring = Command::Ring {
		outer: square(0.0),
		inner: square(2.0),
		color: Color::BLACK,
	};
	let pixel = draw(1.0, vec![ring]);

	assert_eq!((pixel(1, 1), pixel(5, 5)), (BLACK, WHITE));
	let shadow = Command::Shadow {
		shape: square(3.0),
		blur: 4.0,
		color: Color::BLACK,
		cutout: Some(square(4.0)),
	};
	let pixel = draw(1.0, vec![shadow]);

	assert_eq!(pixel(5, 5), WHITE);
	assert!(pixel(3, 5)[0] < 200 && pixel(3, 5)[0] > 0);
	assert!(pixel(1, 5)[0] > pixel(3, 5)[0]);
}

/// グラデーションと画像の向きを確認する。
#[test]
fn gradients_and_images_are_placed() {
	let gradient = Command::Fill {
		shape: Rect::new(0.0, 0.0, 10.0, 5.0).into(),
		brush: Brush::Linear {
			from: Point { x: 0.0, y: 0.0 },
			to: Point { x: 10.0, y: 0.0 },
			stops: vec![(0.0, Color::BLACK), (1.0, Color::WHITE)],
		},
	};
	let image = Command::Image {
		id: 7,
		rect: Rect::new(0.0, 5.0, 10.0, 5.0),
		clip: Rect::new(0.0, 5.0, 10.0, 4.0).into(),
	};
	let pixel = draw(1.0, vec![gradient, image]);

	assert!(pixel(0, 0)[0] < 40 && pixel(9, 0)[0] > 215);
	assert_eq!(pixel(1, 6), [255, 0, 0, 255]);
	assert_eq!(pixel(8, 6), [0, 0, 255, 255]);
	assert_eq!(pixel(1, 9), WHITE);
}

/// 文字が、配置された範囲の中に描かれることを確認する。フォントのない環境では確かめない。
#[test]
fn text_is_drawn() {
	let mut text = ParleyText::new();
	let paragraph = Paragraph {
		spans: vec![Span {
			text: "日H".into(),
			style: TextStyle {
				size: 10.0,
				..TextStyle::default()
			},
		}],
		align: TextAlign::Start,
		wrap: false,
		ellipsis: false,
	};
	let layout = text.layout(&paragraph, None);

	if layout.size().width == 0.0 {
		eprintln!("フォントがないので、文字の描画は確認していない");
		return;
	}

	let mut commands = Vec::new();

	layout.draw(Point { x: 0.0, y: -2.0 }, &mut commands);
	let pixel = draw(1.0, commands);
	let dark = (0..100).filter(|index| pixel(index % 10, index / 10)[0] < 128);

	assert!(dark.count() > 5);
}
