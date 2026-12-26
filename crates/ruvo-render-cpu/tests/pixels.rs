//! 描いた画素を確認する。

use ruvo_platform::*;
use ruvo_render_cpu::CpuRenderer;
use ruvo_text_parley::ParleyText;

/// 10x10の白い画面に命令を描き、画素を読む関数を返す。
fn draw(scale: f32, commands: Vec<Command>) -> impl Fn(u32, u32) -> [u8; 4] {
	let mut renderer = CpuRenderer::new();

	assert!(renderer.set_image(7, 2, 1, [255, 0, 0, 255, 0, 0, 255, 255]));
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
		rtl: false,
		wrap: false,
		ellipsis: false,
		max_lines: None,
		tabs: ruvo_platform::Tabs::default(),
		boxes: Vec::new(),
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

/// 角ごとの、横と縦の半径を作る。
fn radii(corners: [(f32, f32); 4]) -> [Size; 4] {
	corners.map(|(width, height)| Size { width, height })
}

/// 短い辺の半分より大きい角丸と、縦横で違う角丸を、指定のとおりに描く。
#[test]
fn large_and_elliptical_corners_keep_their_shape() {
	let fill = |corners| {
		draw(
			4.0,
			vec![Command::Fill {
				shape: RoundedRect {
					rect: Rect::new(0.0, 0.0, 10.0, 6.0),
					radii: radii(corners),
				},
				brush: Brush::Solid(Color::BLACK),
			}],
		)
	};
	// 左下だけに、高さの半分を超える半径 5。最初の角は尖ったまま。
	let pixel = fill([(0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (5.0, 5.0)]);

	assert_eq!((pixel(0, 0), pixel(39, 23)), (BLACK, BLACK));
	// 半径 3 に切ると、この点は中に入る。
	assert_eq!((pixel(4, 19), pixel(8, 16)), (WHITE, BLACK));

	// だ円。角丸の長方形なら、上の辺のこの点は中に入る。
	let pixel = fill([(5.0, 3.0); 4]);

	assert_eq!((pixel(10, 0), pixel(20, 1)), (WHITE, BLACK));
	assert_eq!((pixel(1, 12), pixel(1, 4)), (BLACK, WHITE));
}

/// 幅のない辺の角に、枠線の色が残らない。
#[test]
fn sides_without_a_border_leave_no_line() {
	let outer = RoundedRect::even(Rect::new(0.0, 0.0, 10.0, 10.0), 4.0);
	let mut inner = outer;

	inner.rect.height = 8.0;
	inner.radii = radii([(4.0, 4.0), (4.0, 4.0), (4.0, 2.0), (4.0, 2.0)]);

	let ring = Command::Ring {
		outer,
		inner,
		color: Color::BLACK,
	};
	let pixel = draw(2.0, vec![ring]);

	for y in 0..8 {
		for x in 0..20 {
			assert_eq!(pixel(x, y), WHITE, "{x},{y}");
		}
	}

	assert_eq!(pixel(10, 18), BLACK);
}

/// 影の端の濃さが、`blur` の半分を標準偏差とするガウスぼかしになる。
#[test]
fn shadows_blur_by_half_of_their_length() {
	let mut renderer = CpuRenderer::new();
	let scene = Scene {
		size: Size {
			width: 200.0,
			height: 200.0,
		},
		scale: 1.0,
		background: Color::WHITE,
		commands: vec![Command::Shadow {
			shape: Rect::new(100.0, -200.0, 400.0, 600.0).into(),
			blur: 20.0,
			color: Color::BLACK,
			cutout: None,
		}],
	};
	let frame = renderer.draw(&scene);
	let darkness = |x: usize| 255 - i32::from(frame.pixels[(100 * 200 + x) * 4]);

	// 正規分布の、-1σ、端、+1σ の濃さ。画素の中央は 0.5 ずれる。
	for (x, expected) in [(89, 37), (99, 122), (109, 211)] {
		assert!((darkness(x) - expected).abs() <= 5, "{x}: {}", darkness(x));
	}
}

/// 影の角の濃さが、その角の丸みだけで決まる。
#[test]
fn shadows_follow_each_corner() {
	let shadow = |radii: [f32; 4]| {
		let shape = RoundedRect {
			rect: Rect::new(20.0, 20.0, 60.0, 60.0),
			radii: radii.map(|radius| Size {
				width: radius,
				height: radius,
			}),
		};
		let scene = Scene {
			size: Size {
				width: 100.0,
				height: 100.0,
			},
			scale: 1.0,
			background: Color::WHITE,
			commands: vec![Command::Shadow {
				shape,
				blur: 8.0,
				color: Color::BLACK,
				cutout: None,
			}],
		};

		CpuRenderer::new().draw(&scene).pixels.to_vec()
	};
	let level = |pixels: &[u8], x: usize, y: usize| i32::from(pixels[(y * 100 + x) * 4]);
	let mixed = shadow([0.0, 20.0, 0.0, 20.0]);
	let sharp = shadow([0.0; 4]);
	let round = shadow([20.0; 4]);

	for (x, y, same) in [
		(21, 21, &sharp),
		(78, 78, &sharp),
		(78, 21, &round),
		(21, 78, &round),
		(50, 19, &sharp),
		(50, 50, &sharp),
	] {
		let (found, expected) = (level(&mixed, x, y), level(same, x, y));

		assert!((found - expected).abs() <= 8, "{x},{y}: {found} {expected}");
	}
}

/// 縦横で倍率の違う変形の中では、ぼかしもその倍率で広がる。
#[test]
fn blurs_follow_uneven_scales() {
	let blurred = |transform: [f32; 6]| {
		draw(
			1.0,
			vec![
				Command::PushTransform(Transform(transform)),
				Command::PushFilter(vec![Filter::Blur(1.0)]),
				black(-50.0, -50.0, 50.0, 100.0),
				Command::PopFilter,
				Command::PopTransform,
			],
		)
	};
	// 縁の右を横に3倍ぼかす。画素の中央までの距離は 2.5 で、標準偏差の 0.83 倍なので約20%になる。
	let wide = blurred([3.0, 0.0, 0.0, 0.1, 5.0, 5.0]);
	// 同じ変形を45度回す。どの画素も、縁から垂直に 3.54 離れているので約12%になる。
	let half = std::f32::consts::FRAC_1_SQRT_2;
	let turned = blurred([3.0 * half, 3.0 * half, -0.1 * half, 0.1 * half, 5.0, 5.0]);

	assert!((199..=209).contains(&wide(7, 5)[0]), "{:?}", wide(7, 5));

	for (x, y) in [(7, 7), (6, 8), (8, 6)] {
		let level = turned(x, y)[0];

		assert!((217..=231).contains(&level), "{x},{y}: {level}");
	}
}

/// `drop-shadow` のぼかしは標準偏差で、ずらす向きは要素の変形に従う。
#[test]
fn drop_shadow_uses_the_deviation_and_the_transform() {
	let shadow = |x: f32, blur: f32| {
		Command::PushFilter(vec![Filter::DropShadow {
			x,
			y: 0.0,
			blur,
			color: Color::BLACK,
		}])
	};
	let white = Command::Fill {
		shape: Rect::new(2.0, 2.0, 3.0, 3.0).into(),
		brush: Brush::Solid(Color::WHITE),
	};
	// 90度回すと、要素の右は画面の下になる。(x, y) は (10 - y, x) へ移る。
	let turned = draw(
		1.0,
		vec![
			Command::PushTransform(Transform([0.0, 1.0, -1.0, 0.0, 10.0, 0.0])),
			shadow(4.0, 0.0),
			white,
			Command::PopFilter,
			Command::PopTransform,
		],
	);

	assert_eq!((turned(6, 7), turned(2, 3)), (BLACK, WHITE));

	// 縁から標準偏差の分だけ離れた所の濃さは、約16%になる。
	let soft = draw(
		10.0,
		vec![
			shadow(0.0, 1.0),
			black(-20.0, -20.0, 25.0, 50.0),
			Command::PopFilter,
		],
	);
	let level = soft(60, 50)[0];

	assert!((205..=225).contains(&level), "{level}");
}

/// 画面の外や切り抜いた部分の中身からも、影とぼかしが届く。
#[test]
fn filters_read_content_outside_the_view() {
	let filter = |filter: Filter| Command::PushFilter(vec![filter]);
	let shadow = |x: f32| Filter::DropShadow {
		x,
		y: 0.0,
		blur: 0.0,
		color: Color::BLACK,
	};
	let left = draw(
		1.0,
		vec![
			filter(shadow(8.0)),
			black(-6.0, 2.0, 4.0, 4.0),
			Command::PopFilter,
		],
	);

	assert_eq!((left(1, 3), left(2, 3)), (WHITE, BLACK));
	assert_eq!((left(5, 5), left(6, 3)), (BLACK, WHITE));

	// 影も切り抜きの外には出ない。まとまりは入れ子にできる。
	let clipped = draw(
		1.0,
		vec![
			Command::PushClip(Rect::new(4.0, 0.0, 4.0, 10.0).into()),
			filter(shadow(3.0)),
			filter(shadow(3.0)),
			black(0.0, 2.0, 3.0, 4.0),
			Command::PopFilter,
			Command::PopFilter,
			Command::PopClip,
		],
	);

	assert_eq!((clipped(3, 3), clipped(4, 3)), (WHITE, BLACK));
	assert_eq!((clipped(7, 3), clipped(8, 3)), (BLACK, WHITE));

	// 画面を覆う四角の縁は外にあり、にじみだけが画面に入る。
	let soft = draw(
		1.0,
		vec![
			filter(Filter::Blur(2.0)),
			black(-20.0, -20.0, 19.0, 50.0),
			Command::PopFilter,
		],
	);

	assert!(soft(0, 5)[0] < 230 && soft(9, 5)[0] == 255);
}

/// 奥行きのある平面は、遠い側が小さく見える。中の文字以外の命令も同じ平面に載る。
#[test]
fn projections_shrink_the_far_side() {
	// 左端は元の高さのまま、右へ行くほど遠くなる。
	let matrix = Projection([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.1, 0.0, 1.0]);
	let far = draw(
		1.0,
		vec![
			Command::PushProjection {
				area: Rect::new(0.0, 0.0, 10.0, 10.0),
				matrix,
			},
			black(0.0, 0.0, 10.0, 10.0),
			Command::PopProjection,
		],
	);

	// x=10 は 10/2 = 5 に、そこでの高さは 10/2 = 5 になる。
	assert_eq!((far(1, 7), far(3, 3), far(6, 2)), (BLACK, BLACK, WHITE));
	assert_eq!((far(4, 4), far(4, 7)), (BLACK, WHITE));

	let hidden = draw(
		1.0,
		vec![
			Command::PushClip(Rect::new(2.0, 0.0, 2.0, 10.0).into()),
			Command::PushProjection {
				area: Rect::new(0.0, 0.0, 10.0, 10.0),
				matrix,
			},
			black(0.0, 0.0, 10.0, 10.0),
			Command::PopProjection,
			Command::PopClip,
		],
	);

	assert_eq!(
		(hidden(1, 1), hidden(2, 1), hidden(4, 1)),
		(WHITE, BLACK, WHITE)
	);
}
