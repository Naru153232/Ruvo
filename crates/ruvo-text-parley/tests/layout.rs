//! OSのフォントで文字を配置し、折り返し、位置、省略を確認する。

use ruvo_platform::*;
use ruvo_text_parley::ParleyText;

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
		rtl: false,
		wrap: true,
		ellipsis: false,
		max_lines: None,
		tabs: ruvo_platform::Tabs::default(),
		boxes: Vec::new(),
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

/// 先頭の字形の位置。描画も入力位置の計算も同じ行揃えを使うことを調べる。
fn first_glyph(layout: &dyn TextLayout) -> f32 {
	let mut commands = Vec::new();

	layout.draw(Point { x: 0.0, y: 0.0 }, &mut commands);
	commands
		.iter()
		.find_map(|command| match command {
			Command::Glyphs(run) => run.glyphs.first().map(|glyph| glyph.x),
			_ => None,
		})
		.unwrap()
}

/// 中央揃えと末尾揃えで文字と選択範囲を同じだけずらす。幅がなければ自然幅を使う。
#[test]
fn aligns_glyphs_and_carets() {
	let Some(mut text) = text_system() else {
		return;
	};
	let mut line = paragraph("aあ");
	let start = text.layout(&line, None);
	let width = start.size().width;

	for (align, shift) in [(TextAlign::Center, 40.0), (TextAlign::End, 80.0)] {
		line.align = align;
		let placed = text.layout(&line, Some(width + 80.0));

		assert!((first_glyph(&*placed) - first_glyph(&*start) - shift).abs() < 0.1);
		assert!((placed.caret(0).x - shift).abs() < 0.1);
		assert!((placed.selection(0..1)[0].x - shift).abs() < 0.1);
		assert_eq!(placed.offset_at(Point { x: shift, y: 5.0 }), 0);
		assert_eq!(
			placed.offset_at(Point {
				x: shift + width,
				y: 5.0
			}),
			4
		);
		assert!((placed.size().width - width).abs() < 0.1);
		let natural = text.layout(&line, None);

		assert!((first_glyph(&*natural) - first_glyph(&*start)).abs() < 0.1);
	}
}

/// 両端揃えでは折り返した行の空白だけを広げ、最終行の字間は変えない。
#[test]
fn justifies_wrapped_lines() {
	let Some(mut text) = text_system() else {
		return;
	};
	let mut line = paragraph("ab ab ab ab");
	let width = text.layout(&paragraph("ab ab"), None).size().width + 5.0;
	let normal = text.layout(&line, Some(width));

	line.align = TextAlign::Justify;
	let placed = text.layout(&line, Some(width));

	assert!(placed.caret(3).x > normal.caret(3).x + 4.0);
	assert!((placed.caret(9).x - normal.caret(9).x).abs() < 0.1);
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

/// 折り返した行の末尾と次の行の先頭を区別し、改行の前後と最後の空の行も指せることを確認する。
#[test]
fn positions_know_their_line() {
	let Some(mut text) = text_system() else {
		return;
	};
	let width = text.layout(&paragraph("日本語"), None).size().width;
	let layout = text.layout(&paragraph("日本語日本語\nab\n"), Some(width + 1.0));

	assert_eq!(layout.size().height, 80.0);

	let at = |x, row: f32| {
		layout.position_at(Point {
			x,
			y: row * 20.0 + 10.0,
		})
	};
	let end = at(1000.0, 0.0);

	assert_eq!((end.offset, end.line_end), (9, true));
	assert_eq!(layout.caret_at(end).y, 0.0);
	assert!(layout.caret_at(end).x > width - 1.0);

	let start = at(-1000.0, 1.0);

	assert_eq!((start.offset, start.line_end), (9, false));
	assert_eq!(
		(layout.caret_at(start).x, layout.caret_at(start).y),
		(0.0, 20.0)
	);

	for (x, row, offset) in [
		(1000.0, 1.0, 18),
		(-1000.0, 2.0, 19),
		(1000.0, 2.0, 21),
		(1000.0, 3.0, 22),
		(-1000.0, 3.0, 22),
	] {
		let position = at(x, row);

		assert_eq!(position.offset, offset, "{x} {row}");
		assert_eq!(layout.caret_at(position).y, row * 20.0, "{x} {row}");
	}

	// 改行だけの行も、選択の範囲として見える。
	assert_eq!(layout.selection(0..22).len(), 3);
}

/// 描いた字形の数を、縦の位置ごとに返す。
fn glyphs_per_line(layout: &dyn TextLayout) -> Vec<usize> {
	let mut commands = Vec::new();
	let mut lines: Vec<(f32, usize)> = Vec::new();

	layout.draw(Point { x: 0.0, y: 0.0 }, &mut commands);

	for command in commands {
		let Command::Glyphs(run) = command else {
			continue;
		};

		for glyph in run.glyphs {
			match lines.last_mut() {
				Some((y, count)) if *y == glyph.y => *count += 1,
				_ => lines.push((glyph.y, 1)),
			}
		}
	}

	lines.into_iter().map(|(_, count)| count).collect()
}

/// 複数行では収まらない行だけを省略し、残りの行と元の文字の位置を保つことを確認する。
#[test]
fn each_line_is_truncated() {
	let Some(mut text) = text_system() else {
		return;
	};
	let words = "ab\na long line of text\ncd\nanother long line";
	let mut long = paragraph(words);

	(long.wrap, long.ellipsis) = (false, true);
	let width = text.layout(&paragraph("a long"), None).size().width;
	let layout = text.layout(&long, Some(width));
	let counts = glyphs_per_line(&*layout);

	assert_eq!(layout.size().height, 80.0);
	assert!(layout.size().width <= width + 0.1);
	assert_eq!((counts.len(), counts[0], counts[2]), (4, 2, 2));
	assert!(counts[1] > 2 && counts[1] <= 6);

	// 省略した行の後も、元の文字列の位置と画面の位置が対応する。
	for (offset, row) in [(1, 0.0), (4, 1.0), (24, 2.0), (27, 3.0)] {
		let caret = layout.caret(offset);
		let point = Point {
			x: caret.x + 0.1,
			y: row * 20.0 + 10.0,
		};

		assert_eq!(caret.y, row * 20.0, "{offset}");
		assert_eq!(layout.offset_at(point), offset);
	}

	let end = |row: f32| {
		layout.offset_at(Point {
			x: 1000.0,
			y: row * 20.0 + 10.0,
		})
	};

	assert_eq!([end(1.0), end(3.0)], [22, words.len()]);
	assert_eq!(layout.selection(0..words.len()).len(), 4);
}

/// タブが、空白 8 つ分の間隔の位置へ進むことを確認する。
#[test]
fn tabs_reach_the_next_stop() {
	let Some(mut text) = text_system() else {
		return;
	};
	let blank = text.layout(&paragraph("a a"), None);
	let stop = (blank.caret(2).x - blank.caret(1).x) * 8.0;

	for wrap in [false, true] {
		let mut line = paragraph("a\tb\t\tc\n\td");

		line.wrap = wrap;
		let layout = text.layout(&line, Some(1000.0));

		for (offset, stops) in [(2, 1.0), (4, 2.0), (5, 3.0), (8, 1.0)] {
			assert!(
				(layout.caret(offset).x - stop * stops).abs() < 0.1,
				"{offset}"
			);
		}
	}

	// 折り返した後のタブは、新しい行の始まりから数える。
	let layout = text.layout(&paragraph("a\tb\tc\td"), Some(stop * 2.0 + 1.0));

	assert_eq!((layout.caret(4).x, layout.caret(4).y), (0.0, 20.0));
	assert_eq!(layout.caret(6).y, 20.0);
	assert!((layout.caret(6).x - stop).abs() < 0.1);
}

/// 行数の上限を超えた分を切り、高さを上限の行数にすることを確認する。
#[test]
fn lines_are_clamped() {
	let Some(mut text) = text_system() else {
		return;
	};
	let words = "hello world again and again";
	let width = text.layout(&paragraph("hello world"), None).size().width;

	for ellipsis in [true, false] {
		let mut clamped = paragraph(words);

		clamped.ellipsis = ellipsis;
		clamped.max_lines = Some(2);

		let size = text.layout(&clamped, Some(width)).size();

		assert_eq!(size.height, 40.0);
		assert!(size.width <= width + 0.1);
	}
}

/// `a <b>b</b>, c` のように、2つ目のスパンを文中の要素で囲んだ段落を作る。
fn boxed(texts: [&str; 3], width: f32, align: InlineAlign) -> Paragraph {
	let mut result = paragraph(texts[0]);
	let style = result.spans[0].style.clone();
	let start = texts[0].len();

	result.spans = (texts.iter())
		.map(|text| Span {
			text: (*text).into(),
			style: style.clone(),
		})
		.collect();
	result.boxes = vec![InlineBox {
		range: start..start + texts[1].len(),
		parent: None,
		before: width,
		after: width,
		style,
		align,
	}];
	result
}

/// 飾り線のない書式や文中の余白を挟んでも、下線と影が隣の文字に移らない。
#[test]
fn decorations_and_shadows_keep_their_style_index() {
	let Some(mut text) = text_system() else {
		return;
	};

	for nested in [false, true] {
		let mut words = boxed(["aa", "bb", "cc"], 3.0, InlineAlign::Baseline);

		if !nested {
			words.boxes.clear();
		}

		words.spans[1].style.decorations = vec![Decoration::new(LinePlace::Under)];
		words.spans[2].style.shadows = vec![TextShadow {
			x: 1.0,
			y: 2.0,
			blur: 0.0,
			color: Color::BLACK,
		}];
		let layout = text.layout(&words, None);
		let mut commands = Vec::new();

		layout.draw(Point::default(), &mut commands);
		let lines: Vec<_> = commands
			.iter()
			.filter_map(|command| match command {
				Command::Fill { shape, .. } => Some(shape.rect),
				_ => None,
			})
			.collect();

		assert_eq!(lines.len(), 1);
		assert!(lines[0].x >= layout.caret(2).x - 0.1);
		assert!(lines[0].x + lines[0].width <= layout.caret(4).x + 0.1);
		let shadows = commands
			.iter()
			.filter(|item| matches!(item, Command::PushTransform(_)));

		assert_eq!(shadows.count(), 1);
	}
}

/// 文中の要素の余白は幅を増やし、位置の数え方と改行できる所を変えない。
#[test]
fn inline_boxes_take_space() {
	let Some(mut text) = text_system() else {
		return;
	};
	let plain = text.layout(&paragraph("aa bb, cc"), None);
	let boxed_text = boxed(["aa ", "bb", ", cc"], 10.0, InlineAlign::Baseline);
	let layout = text.layout(&boxed_text, None);
	let parts = layout.boxes();

	assert!((layout.size().width - plain.size().width - 20.0).abs() < 0.5);
	assert_eq!(layout.size().height, 20.0);
	assert!((layout.caret(9).x - plain.caret(9).x - 20.0).abs() < 0.5);
	assert_eq!(
		layout.offset_at(Point {
			x: layout.caret(8).x,
			y: 10.0
		}),
		8
	);
	assert_eq!(parts.len(), 1);
	assert!((parts[0].rect.x - plain.caret(3).x).abs() < 0.5);
	assert!(parts[0].starts && parts[0].ends);

	// 句点は要素から離れず、要素の前の空白では改行する。
	let narrow = text.layout(&boxed_text, Some(plain.caret(5).x + 5.0));
	let line_of = |offset| (narrow.caret(offset).y / 20.0).round();

	assert_eq!(
		[line_of(0), line_of(3), line_of(5), line_of(7)],
		[0.0, 1.0, 1.0, 2.0]
	);
}

/// 上下の揃え方は、行の高さと、囲む枠の位置を変える。
#[test]
fn inline_boxes_are_raised() {
	let Some(mut text) = text_system() else {
		return;
	};
	let mut part = |align| {
		let layout = text.layout(&boxed(["a", "b", "c"], 0.0, align), None);

		(
			layout.size().height,
			layout.boxes()[0].rect.y - (layout.baseline()),
		)
	};
	let base = part(InlineAlign::Baseline);
	let raised = part(InlineAlign::Raise(6.0));
	let lowered = part(InlineAlign::Raise(-6.0));

	assert_eq!([base.0, raised.0, lowered.0], [20.0, 26.0, 26.0]);
	assert!((base.1 - raised.1 - 6.0).abs() < 0.6);
	assert!((lowered.1 - base.1 - 6.0).abs() < 0.6);
}

/// 右から左へ書く段落は、最初の文字の種類によらず右端から並べる。
#[test]
fn right_to_left_paragraphs_start_at_the_right() {
	let Some(mut text) = text_system() else {
		return;
	};

	for words in ["\u{05d0}\u{05d1}", "ab"] {
		let mut value = paragraph(words);

		value.rtl = true;
		let start = text.layout(&value, Some(200.0)).selection(0..words.len());

		assert!((start[0].x + start[0].width - 200.0).abs() < 0.1, "{words}");
		value.align = TextAlign::End;
		let end = text.layout(&value, Some(200.0)).selection(0..words.len());

		assert!(end[0].x.abs() < 0.1, "{words}");
	}
}
