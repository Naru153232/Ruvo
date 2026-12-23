//! OSのフォントで文字を配置し、折り返し、位置、省略を確認する。

use velix_platform::*;
use velix_text_parley::ParleyText;

/// 1つの書式の段落を作る。
fn paragraph(text: &str) -> Paragraph {
	Paragraph {
		spans: vec![Span {
			text: text.into(),
			style: TextStyle {
				line_height: Some(20.0),
				..TextStyle::default()
			},
		}],
		align: TextAlign::Start,
		wrap: true,
		ellipsis: false,
	}
}

/// フォントのある環境だけで使う配置の道具を返す。
fn text_system() -> Option<ParleyText> {
	let mut text = ParleyText::new();
	let usable = text.layout(&paragraph("a"), None).size().width > 0.0;
	if !usable {
		eprintln!("フォントがないので確認していない");
	}
	usable.then_some(text)
}

/// 折り返さない幅で置くと1行になり、狭めると行が増えることを確認する。
#[test]
fn lines_break_at_the_width() {
	let Some(mut text) = text_system() else {
		return;
	};
	for words in ["hello world again", "日本語の文章を折り返す"] {
		let natural = text.layout(&paragraph(words), None).size();
		assert_eq!(natural.height, 20.0);
		let same = text.layout(&paragraph(words), Some(natural.width)).size();
		assert_eq!(same.height, 20.0);
		let half = text
			.layout(&paragraph(words), Some(natural.width / 2.0))
			.size();
		assert!(half.height >= 40.0 && half.width <= natural.width / 2.0 + 0.1);
	}
	assert_eq!(text.layout(&paragraph("a\nb"), None).size().height, 40.0);
	assert_eq!(text.layout(&paragraph(""), None).size().height, 20.0);
}

/// キャレットの位置と、点から求めた位置が一致することを確認する。
#[test]
fn carets_and_points_agree() {
	let Some(mut text) = text_system() else {
		return;
	};
	let layout = text.layout(&paragraph("aあb"), None);
	for offset in [0, 1, 4, 5] {
		let caret = layout.caret(offset);
		assert_eq!(caret.height, 20.0);
		let point = Point {
			x: caret.x + 0.1,
			y: 5.0,
		};
		assert_eq!(layout.offset_at(point), offset);
	}
	let selection = layout.selection(1..4);
	assert_eq!(selection.len(), 1);
	assert!((selection[0].width - (layout.caret(4).x - layout.caret(1).x)).abs() < 0.1);
}

/// 収まらない段落の末尾が「…」になり、幅に収まることを確認する。
#[test]
fn overflowing_text_is_truncated() {
	let Some(mut text) = text_system() else {
		return;
	};
	let mut long = paragraph("a long line of text");
	(long.wrap, long.ellipsis) = (false, true);
	let natural = text.layout(&long, None).size().width;
	let short = text.layout(&long, Some(natural / 2.0)).size();
	assert!(short.width <= natural / 2.0 + 0.1 && short.width > natural / 4.0);
	assert_eq!(text.layout(&long, Some(natural)).size().width, natural);
}

/// 壊れたフォントを断ることを確認する。
#[test]
fn invalid_fonts_are_rejected() {
	assert!(ParleyText::new().register_font(vec![1, 2, 3]).is_err());
}
