//! 変わった部分だけを描き直した画面が、全体を描いた画面と1画素も違わないことを確認する。

mod support;

#[path = "support/app.rs"]
mod app;

use std::path::Path;

use app::{App, EXAMPLES};
use support::*;
use velix_platform::*;
use velix_render_cpu::{Area, CpuRenderer};

const INK: Color = Color::rgba(0.1, 0.2, 0.5, 1.0);

/// 続けて描いた結果と、最初から描いた結果を比べる。`name` は失敗したときに表示する。
fn assert_same(kept: &mut CpuRenderer, scene: &Scene, name: &str) {
	let expected = renderer().draw(scene).pixels.to_vec();
	let frame = kept.draw(scene);
	let (most, count) = difference(&expected, frame.pixels);

	assert_eq!(count, 0, "{name}: 最大の差 {most}、{:?}", kept.redrawn());
}

/// 前の画面から次の画面へ進み、描き直した範囲を返す。
fn step(before: Vec<Command>, after: Vec<Command>, scale: f32) -> Vec<Area> {
	let mut kept = renderer();

	kept.draw(&scene(scale, before));
	assert_same(&mut kept, &scene(scale, after), "1回の変更");

	kept.redrawn().to_vec()
}

/// 範囲の画素数の合計を返す。
fn pixels(areas: &[Area]) -> usize {
	areas.iter().map(Area::pixels).sum()
}

/// 同じ画面は描き直さず、離れた2か所の変更ではその周りだけを描き直す。
#[test]
fn only_changed_places_are_redrawn() {
	let dots = |colors: [Color; 3]| {
		let places = [(4.0, 4.0), (70.0, 50.0), (140.0, 100.0)];
		let mut commands = vec![fill(rounded(2.0, 2.0, 156.0, 116.0, 8.0), Color::WHITE)];

		commands.extend(
			places
				.iter()
				.zip(colors)
				.map(|((x, y), color)| fill(rounded(*x, *y, 10.0, 10.0, 3.0), color)),
		);
		commands
	};

	assert!(step(dots([INK; 3]), dots([INK; 3]), 2.0).is_empty());

	let areas = step(dots([INK; 3]), dots([Color::BLACK, INK, Color::BLACK]), 2.0);

	assert_eq!(areas.len(), 2, "{areas:?}");
	assert!(pixels(&areas) < 2 * 26 * 26, "{areas:?}");
}

/// 命令が増減しても、前後にある同じ命令は描き直さない。
#[test]
fn inserted_commands_do_not_disturb_the_rest() {
	let row = |index: usize| {
		let y = 4.0 + index as f32 * 10.0;

		fill(Rect::new(4.0, y, 100.0, 8.0), INK)
	};
	let all: Vec<Command> = (0..10).map(row).collect();
	let mut fewer = all.clone();

	fewer.remove(7);
	fewer.remove(2);

	for (before, after) in [(&all, &fewer), (&fewer, &all)] {
		let areas = step(before.clone(), after.clone(), 1.0);

		assert_eq!(areas.len(), 2, "{areas:?}");
		assert!(pixels(&areas) <= 2 * 160 * 10, "{areas:?}");
	}
}

/// 不透明度のまとまりの区切りだけが変わっても、重なりの見え方が正しく変わる。
#[test]
fn regrouping_is_noticed() {
	let left = fill(Rect::new(10.0, 10.0, 40.0, 40.0), INK);
	let right = fill(Rect::new(30.0, 20.0, 40.0, 40.0), Color::BLACK);
	let push = || Command::PushOpacity(0.5);
	let together = vec![push(), left.clone(), right.clone(), Command::PopOpacity];
	let apart = vec![
		push(),
		left,
		Command::PopOpacity,
		push(),
		right,
		Command::PopOpacity,
	];

	for scale in [1.0, 1.5] {
		assert!(!step(together.clone(), apart.clone(), scale).is_empty());
		assert!(!step(apart.clone(), together.clone(), scale).is_empty());
	}
}

/// 切り抜きや変形だけが変わったときは、中の命令が同じでも描き直す。
#[test]
fn surrounding_state_is_compared() {
	let inside = |push: Command, pop: Command| {
		vec![push, fill(rounded(10.0, 10.0, 60.0, 60.0, 9.0), INK), pop]
	};
	let clip = |width: f32| {
		inside(
			Command::PushClip(rounded(0.0, 0.0, width, 80.0, 6.0)),
			Command::PopClip,
		)
	};
	let turn = |angle: f32| {
		inside(
			Command::PushTransform(
				Transform::translate(60.0, 20.0).then_inner(&Transform::rotate(angle)),
			),
			Command::PopTransform,
		)
	};

	assert!(!step(clip(40.0), clip(50.0), 1.5).is_empty());
	assert!(!step(turn(0.1), turn(0.2), 1.5).is_empty());
	assert!(!step(turn(0.1), clip(50.0), 1.5).is_empty());
}

/// 同じ番号の画像の中身を替えたり捨てたりすると、命令が同じでも描き直す。
#[test]
fn replaced_images_are_redrawn() {
	let picture = scene(
		2.0,
		vec![Command::Image {
			id: PICTURE,
			rect: Rect::new(20.0, 20.0, 30.0, 30.0),
			clip: rounded(20.0, 20.0, 30.0, 30.0, 5.0),
		}],
	);
	let mut kept = renderer();

	kept.draw(&picture);
	assert!(kept.set_image(PICTURE, 1, 1, [0, 255, 0, 255]));

	let green = kept.draw(&picture).pixels.to_vec();
	let at = (70 * 320 + 70) * 4;

	assert_eq!(green[at..at + 4], [0, 255, 0, 255]);
	assert!(pixels(kept.redrawn()) < 70 * 70);

	kept.remove_image(PICTURE);

	let empty = kept.draw(&picture).pixels.to_vec();

	assert_eq!(empty[at..at + 4], [244, 246, 250, 255]);
}

/// 大きさ、倍率、背景の変更と、作業領域の破棄の後は全体を描く。
#[test]
fn whole_screen_changes_redraw_everything() {
	let mut kept = renderer();
	let mut picture = scene(2.0, scenes()[2].1.clone());
	let whole = |kept: &CpuRenderer| pixels(kept.redrawn());

	kept.draw(&picture);
	assert_eq!(whole(&kept), 320 * 240);

	picture.background = Color::BLACK;
	assert_same(&mut kept, &picture, "背景");
	assert_eq!(whole(&kept), 320 * 240);

	picture.scale = 1.0;
	assert_same(&mut kept, &picture, "倍率");
	picture.size.width = 90.0;
	assert_same(&mut kept, &picture, "幅");
	assert_eq!(whole(&kept), 90 * 120);

	kept.trim();
	assert!(kept.set_image(PICTURE, 1, 1, [0, 255, 0, 255]));
	kept.draw(&picture);
	assert_eq!(whole(&kept), 90 * 120);
}

/// ホストが前の画素を預けた場合も、預けない場合も、全体を描いた画面と一致する。
#[test]
fn host_pixels_are_reused_only_when_kept() {
	let mut kept = renderer();
	let mut commands = scenes()[0].1.clone();
	let mut first = vec![0; 320 * 240 * 4];

	assert!(kept.draw_into(&scene(2.0, commands.clone()), &mut first));
	kept.keep(Box::new(first));
	commands[0] = fill(Rect::new(9.0, 9.0, 20.0, 20.0), INK);

	let second = scene(2.0, commands.clone());
	let expected = renderer().draw(&second).pixels.to_vec();
	let mut pixels_now = vec![7; 320 * 240 * 4];

	assert!(kept.draw_into(&second, &mut pixels_now));
	assert_eq!(pixels_now, expected);
	assert!(pixels(kept.redrawn()) < 90 * 70, "{:?}", kept.redrawn());

	// 預けていないので、もう一度全体を描く。
	pixels_now.fill(7);
	assert!(kept.draw_into(&second, &mut pixels_now));
	assert_eq!(pixels_now, expected);
	assert_eq!(pixels(kept.redrawn()), 320 * 240);
	assert_eq!(kept.draw(&second).pixels, expected);
}

/// 同じ種からは同じ並びになる乱数。
struct Random(u64);

impl Random {
	/// 0以上 `limit` 未満の整数を返す。
	fn below(&mut self, limit: usize) -> usize {
		self.0 ^= self.0 << 13;
		self.0 ^= self.0 >> 7;
		self.0 ^= self.0 << 17;

		(self.0 >> 16) as usize % limit
	}

	/// 0以上 `limit` 未満の、4分の1刻みの数を返す。
	fn length(&mut self, limit: usize) -> f32 {
		self.below(limit * 4) as f32 / 4.0
	}

	/// 半透明を含む色を返す。
	fn color(&mut self) -> Color {
		let mut part = || self.below(256) as u8;

		Color::from_rgba8(part(), part(), part(), part().max(40))
	}

	/// 画面の外へはみ出すこともある角丸の四角形を返す。
	fn shape(&mut self) -> RoundedRect {
		let radius = [0.0, 0.0, 5.0, 9.5][self.below(4)];
		let (x, y) = (self.length(170) - 10.0, self.length(130) - 10.0);

		rounded(x, y, self.length(60) + 1.0, self.length(40) + 1.0, radius)
	}

	/// 描く命令を1つ返す。
	fn command(&mut self) -> Command {
		let shape = self.shape();
		let color = self.color();

		match self.below(7) {
			0 | 1 => fill(shape, color),
			2 => Command::Shadow {
				shape,
				blur: self.length(16),
				color,
				cutout: (self.below(2) == 0).then_some(shape),
			},
			3 => Command::Ring {
				outer: shape,
				inner: shape
					.rect
					.inset(Insets {
						top: 1.5,
						right: 1.0,
						bottom: 1.5,
						left: 2.0,
					})
					.into(),
				color,
			},
			4 => Command::Image {
				id: PICTURE,
				rect: shape.rect,
				clip: shape,
			},
			5 => {
				let mut run = text(shape.rect.x, shape.rect.y, self.length(24) + 6.0, color);

				run.embolden = self.below(3) == 0;
				run.skew = [0.0, 14.0][self.below(2)];
				Command::Glyphs(run)
			}
			_ => Command::Fill {
				shape,
				brush: Brush::Linear {
					from: Point {
						x: shape.rect.x,
						y: shape.rect.y,
					},
					to: Point {
						x: shape.rect.right(),
						y: shape.rect.bottom(),
					},
					stops: vec![(0.0, color), (1.0, self.color())],
				},
			},
		}
	}

	/// 切り抜き、不透明度、変形のどれかで囲んだ、または囲まない命令の並びを返す。
	fn group(&mut self, depth: usize) -> Vec<Command> {
		let inside: Vec<Command> = (0..self.below(4) + 1)
			.flat_map(|_| match depth < 3 && self.below(3) == 0 {
				true => self.group(depth + 1),
				false => vec![self.command()],
			})
			.collect();
		let (push, pop) = match self.below(4) {
			0 => (Command::PushClip(self.shape()), Command::PopClip),
			1 => (
				Command::PushOpacity(self.below(10) as f32 / 10.0),
				Command::PopOpacity,
			),
			2 => {
				let turn = Transform::translate(self.length(80), self.length(60))
					.then_inner(&Transform::rotate(self.length(6)))
					.then_inner(&Transform::scale(0.5 + self.length(2), 0.5));

				(Command::PushTransform(turn), Command::PopTransform)
			}
			_ => return inside,
		};

		[vec![push], inside, vec![pop]].concat()
	}

	/// まとまりを1つ、差し替える、足す、除く、または入れ替える。
	fn change(&mut self, groups: &mut Vec<Vec<Command>>) {
		let at = self.below(groups.len());

		match self.below(4) {
			0 => groups[at] = self.group(0),
			1 => groups.insert(at, self.group(0)),
			2 if groups.len() > 3 => {
				groups.remove(at);
			}
			_ => groups.swap(at, 0),
		}
	}
}

/// 影、透明、変形、切り抜き、文字を無作為に重ね、変更を続けても一致する。
#[test]
fn random_changes_match_a_full_redraw() {
	let mut partial = 0;

	for seed in 1..=60 {
		let mut random = Random(0x9e37_79b9_7f4a_7c15_u64.wrapping_mul(seed));
		let scale = [1.0, 1.25, 1.5, 2.0, 3.0][random.below(5)];
		let mut groups: Vec<_> = (0..12).map(|_| random.group(0)).collect();
		let mut kept = renderer();

		for turn in 0..12 {
			let now = scene(scale, groups.concat());

			assert_same(&mut kept, &now, &format!("種 {seed}、{turn} 回目"));

			let whole = usize::from(CpuRenderer::dimensions(&now).0)
				* usize::from(CpuRenderer::dimensions(&now).1);

			partial += usize::from(pixels(kept.redrawn()) < whole);
			random.change(&mut groups);
		}
	}

	// 全体の描き直しばかりでは、比べたことにならない。
	assert!(partial > 300, "{partial}");
}

/// アプリを操作し、頼まれたすべての画面を比べる。
fn exercise(name: &str, mut app: App) {
	let [mut kept, mut full] = [CpuRenderer::new(), CpuRenderer::new()];
	let mut expected = Vec::new();
	let mut frames = 0;

	kept.set_partial(true);

	app.exercise(|scene| {
		let (width, height) = CpuRenderer::dimensions(scene);

		// 前の画素を預けない描き方では、毎回全体を描く。
		expected.resize(usize::from(width) * usize::from(height) * 4, 0);
		assert!(full.draw_into(scene, &mut expected));

		let (most, count) = difference(&expected, kept.draw(scene).pixels);

		assert_eq!(count, 0, "{name} {frames}: 最大の差 {most}");
		frames += 1;
	});

	assert!(frames > 1, "{name}");
}

/// サンプルを電話の大きさで操作する。文字にはその環境のフォントを使う。
#[test]
fn examples_match_a_full_redraw() {
	for name in EXAMPLES {
		exercise(name, App::example(name, Viewport::new(390.0, 700.0, 1.5)));
	}
}

/// 影のある一覧をスクロールし、上で図形を回す。
#[test]
fn scrolling_and_animation_match_a_full_redraw() {
	let feed = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support/feed");

	exercise(
		"長い一覧",
		App::load(&feed, Viewport::new(390.0, 600.0, 1.5)),
	);
}

/// 右端にかかる角丸の切り抜きでも、異常終了しない。
#[test]
fn rounded_clips_crossing_the_right_edge_are_drawn() {
	for scale in [1.0, 2.0] {
		let clip = rounded(SIZE.width + 5.0 - 100.0, 18.75, 100.0, 45.0, 5.0);
		let color = Color::from_rgba8(1, 2, 3, 255);
		let pushed = vec![
			Command::PushClip(clip),
			fill(clip.rect, color),
			Command::PopClip,
		];
		let image = vec![Command::Image {
			id: PICTURE,
			rect: clip.rect,
			clip,
		}];

		for commands in [pushed, image] {
			renderer().draw(&scene(scale, commands));
		}
	}

	// 角の半径が大きく、右端をまたぐ小さな画像。
	let clip = rounded(154.75, 52.75, 12.5, 10.5, 9.5);
	let image = Command::Image {
		id: PICTURE,
		rect: clip.rect,
		clip,
	};

	renderer().draw(&scene(1.25, vec![image]));
}
