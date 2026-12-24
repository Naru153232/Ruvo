//! 画像を展開する大きさを確認する。

use velix_shell_macos::picture::{MAX_SIDE, fit};

/// 上限以下の画像は、元の大きさのまま使う。
#[test]
fn keeps_small_pictures() {
	assert_eq!(fit(640, 480), Some((640, 480)));
	assert_eq!(fit(4096, 4096), Some((MAX_SIDE, MAX_SIDE)));
}

/// 大きな画像は、縦横比を保って縮める。
#[test]
fn shrinks_large_pictures() {
	assert_eq!(fit(8192, 4096), Some((4096, 2048)));
	assert_eq!(fit(1000, 10_000), Some((410, 4096)));
}

/// 極端に細長い画像でも、大きさは0にならない。
#[test]
fn never_shrinks_to_nothing() {
	assert_eq!(fit(1_000_000, 1), Some((4096, 1)));
	assert_eq!(fit(0, 10), None);
}

/// 展開するとメモリを使い切る大きさは、縮める前に断る。
#[test]
fn refuses_huge_pictures() {
	assert_eq!(fit(10_000, 10_000), Some((MAX_SIDE, MAX_SIDE)));
	assert_eq!(fit(60_000, 60_000), None);
	assert_eq!(fit(usize::MAX, 2), None);
}
