//! 保存した画像と比べて、見た目が意図せず変わらないことを確認する。
//!
//! 見た目を変えたときは `VELIX_UPDATE_GOLDEN=1 cargo test -p velix-render-cpu --test golden`
//! で画像を作り直し、差を目で確かめてから記録する。

mod support;

use std::path::Path;

use support::*;
use velix_platform::{Color, Command};

/// CPUの種類による丸めの違いとして許す、成分ごとの差。
const TOLERANCE: u8 = 2;

/// すべての画面を、等倍、1.5倍、2倍で比べる。失敗した画像は一時領域に残す。
#[test]
fn pictures_match_the_saved_ones() {
	let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
	let update = std::env::var_os("VELIX_UPDATE_GOLDEN").is_some();
	let mut failures = Vec::new();
	let mut renderer = renderer();

	for (name, commands) in scenes() {
		for scale in [1.0, 1.5, 2.0] {
			let file = format!("{name}@{scale}.png");
			let frame = renderer.draw(&scene(scale, commands.clone()));

			if update {
				write_png(&folder.join(&file), frame.width, frame.height, frame.pixels);
				continue;
			}

			let (width, height, expected) = read_png(&folder.join(&file));

			assert_eq!((width, height), (frame.width, frame.height), "{file}");
			let (most, count) = difference(&expected, frame.pixels);

			println!("{file}: 最大の差 {most}、違う画素 {count}");

			if most > TOLERANCE {
				let actual = Path::new(env!("CARGO_TARGET_TMPDIR")).join(&file);

				write_png(&actual, width, height, frame.pixels);
				failures.push(format!("{file}: 最大の差 {most}、{count} 画素 {actual:?}"));
			}
		}
	}

	assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// 斜体のないフォントを傾けると、CSS と同じく文字の上側が右へ寄ることを確認する。
#[test]
fn synthetic_italics_lean_to_the_right() {
	let mut run = text(20.0, 80.0, 60.0, Color::BLACK);

	run.glyphs.truncate(1);
	run.skew = 14.0;

	let mut renderer = renderer();
	let frame = renderer.draw(&scene(1.0, vec![Command::Glyphs(run)]));

	let first_dark = |y: usize| {
		let row = &frame.pixels[y * 640..][..640];
		let dark = row.as_chunks::<4>().0.iter().position(|p| p[0] < 100);

		dark.expect("この行に字形がある")
	};

	assert!(first_dark(42) > first_dark(76) + 5);
}
