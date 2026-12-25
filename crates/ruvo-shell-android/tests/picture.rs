//! 写真の撮影方向に合わせて、画素の並びを直すことを確認する。

use ruvo_shell_android::picture::upright;
use ruvo_shell_android::services::Image;

/// 1画素を1つの番号で表した画像を作る。
fn image(width: u16, height: u16, marks: &[u8]) -> Image {
	Image {
		width,
		height,
		pixels: marks.iter().flat_map(|mark| [*mark; 4]).collect(),
		natural: ruvo_platform::Size {
			width: width.into(),
			height: height.into(),
		},
	}
}

/// 正しい向きは幅3、高さ2で `123` `456`。EXIF の向きごとの保存の仕方から、元に戻る。
#[test]
fn restores_every_orientation() {
	let expected = image(3, 2, &[1, 2, 3, 4, 5, 6]);
	let stored = [
		(1, image(3, 2, &[1, 2, 3, 4, 5, 6])),
		(2, image(3, 2, &[3, 2, 1, 6, 5, 4])),
		(3, image(3, 2, &[6, 5, 4, 3, 2, 1])),
		(4, image(3, 2, &[4, 5, 6, 1, 2, 3])),
		(5, image(2, 3, &[1, 4, 2, 5, 3, 6])),
		(6, image(2, 3, &[3, 6, 2, 5, 1, 4])),
		(7, image(2, 3, &[6, 3, 5, 2, 4, 1])),
		(8, image(2, 3, &[4, 1, 5, 2, 6, 3])),
	];

	for (orientation, image) in stored {
		assert_eq!(upright(image, orientation), expected, "{orientation}");
	}
}

/// 向きが分からないときと、画素の数が合わないときは、そのまま返す。
#[test]
fn keeps_unknown_images() {
	for orientation in [-1, 0, 9] {
		let original = image(2, 1, &[1, 2]);

		assert_eq!(upright(original.clone(), orientation), original);
	}

	let broken = image(2, 2, &[1, 2, 3]);

	assert_eq!(upright(broken.clone(), 6), broken);
}
