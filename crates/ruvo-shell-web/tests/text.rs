//! 固定幅の代役で計測し、行の分割とキャレットの位置を確かめる。

use std::rc::Rc;

use ruvo_platform::{
	BoxPart, Command, InlineAlign, InlineBox, Paragraph, Point, Span, TextAlign, TextLayout,
	TextStyle, TextSystem,
};
use ruvo_shell_web::text::{BrowserText, FontFile, FontKey, FontMetrics, Measure};

/// ASCII は大きさの半分、それ以外は大きさと同じ幅とみなす。
struct Fixed;

impl Measure for Fixed {
	/// 文字の種類から幅を決める。
	fn width(&self, font: &FontKey, letter_spacing: f32, text: &str) -> f32 {
		text.chars()
			.map(|c| if c.is_ascii() { 0.5 } else { 1.0 } * font.size() + letter_spacing)
			.sum()
	}

	/// 大きさを 8 対 2 に分ける。
	fn metrics(&self, font: &FontKey) -> FontMetrics {
		FontMetrics {
			ascent: font.size() * 0.8,
			descent: font.size() * 0.2,
		}
	}

	/// 計測には影響しない。
	fn add_font(&self, _file: &FontFile, _bytes: &[u8]) -> Result<(), String> {
		Ok(())
	}
}

/// 10px の文字の段落を作る。
fn paragraph(texts: &[&str]) -> Paragraph {
	let style = TextStyle {
		size: 10.0,
		..TextStyle::default()
	};

	Paragraph {
		spans: (texts.iter())
			.map(|text| Span {
				text: (*text).to_owned(),
				style: style.clone(),
			})
			.collect(),
		align: TextAlign::Start,
		rtl: false,
		wrap: true,
		ellipsis: false,
		max_lines: None,
		tabs: ruvo_platform::Tabs::default(),
		boxes: Vec::new(),
	}
}

/// 配置する。
fn layout(paragraph: &Paragraph, width: Option<f32>) -> Rc<dyn TextLayout> {
	BrowserText::new(Fixed).layout(paragraph, width)
}

/// 描く文字列と位置を取り出す。
fn runs(layout: &dyn TextLayout) -> Vec<(String, f32, f32)> {
	let mut commands = Vec::new();

	layout.draw(Point::default(), &mut commands);
	commands
		.into_iter()
		.map(|command| match command {
			Command::Text(run) => (run.text, run.origin.x, run.origin.y),
			other => panic!("文字以外の命令: {other:?}"),
		})
		.collect()
}

/// 空白で折り返し、行末の空白を描かない。
#[test]
fn wraps_at_spaces() {
	let layout = layout(&paragraph(&["aaa bbb ccc"]), Some(36.0));

	assert_eq!(
		runs(&*layout),
		[("aaa bbb".into(), 0.0, 8.0), ("ccc".into(), 0.0, 18.0)]
	);
	assert_eq!((layout.size().width, layout.size().height), (35.0, 20.0));
}

/// 日本語は文字の間で折り返し、句点を行頭に置かない。
#[test]
fn wraps_japanese_without_leading_punctuation() {
	let layout = layout(&paragraph(&["日本語です。"]), Some(50.0));
	let lines: Vec<String> = runs(&*layout).into_iter().map(|run| run.0).collect();

	assert_eq!(lines, ["日本語で", "す。"]);
}

/// 幅0では最も細かく分け、長い単語は途中で切らない。
#[test]
fn zero_width_gives_the_longest_word() {
	assert_eq!(
		layout(&paragraph(&["aa bbbb c"]), Some(0.0)).size().width,
		20.0
	);
}

/// 測った幅をそのまま渡しても、行数は変わらない。
#[test]
fn natural_width_fits_itself() {
	let paragraph = paragraph(&["数える", ": ", "12 回"]);
	let natural = layout(&paragraph, None).size();

	assert_eq!(layout(&paragraph, Some(natural.width)).size(), natural);
}

/// 改行で終わる文字列は、最後に空の行を持つ。空の段落も1行の高さを持つ。
#[test]
fn newlines_make_empty_lines() {
	let trailing = layout(&paragraph(&["a\n"]), None);

	assert_eq!(trailing.size().height, 20.0);
	assert_eq!(trailing.caret(2).y, 10.0);
	assert_eq!(trailing.caret(1).x, 5.0);
	assert_eq!(
		layout(&paragraph(&["a\r\n\r\nb"]), None).size().height,
		30.0
	);
	assert_eq!(layout(&paragraph(&[""]), None).size().height, 10.0);
	assert!(layout(&paragraph(&[]), Some(10.0)).size().height > 0.0);
}

/// 中央と右に揃える。
#[test]
fn aligns_lines() {
	let mut centered = paragraph(&["aa\naaaa"]);

	centered.align = TextAlign::Center;
	let positions: Vec<f32> = (runs(&*layout(&centered, Some(40.0))).iter())
		.map(|run| run.1)
		.collect();

	assert_eq!(positions, [15.0, 10.0]);
	centered.align = TextAlign::End;
	assert_eq!(runs(&*layout(&centered, Some(40.0)))[0].1, 30.0);
}

/// 両端揃えは、最後の行を除いて右端まで広げる。
#[test]
fn justifies_all_but_the_last_line() {
	let mut justified = paragraph(&["aa bb cc"]);

	justified.align = TextAlign::Justify;
	let placed = runs(&*layout(&justified, Some(30.0)));

	assert_eq!(placed.len(), 3);
	assert_eq!((placed[1].0.as_str(), placed[1].1), ("bb", 20.0));
	assert_eq!((placed[2].0.as_str(), placed[2].1), ("cc", 0.0));
}

/// 収まらない行の末尾を省略し、幅を超えない。
#[test]
fn truncates_with_an_ellipsis() {
	let mut single = paragraph(&["abcd", "efgh"]);

	single.wrap = false;
	single.ellipsis = true;
	let layout = layout(&single, Some(27.0));
	let texts: Vec<String> = runs(&*layout).into_iter().map(|run| run.0).collect();

	assert_eq!(texts, ["abc", "…"]);
	assert_eq!(layout.size().width, 25.0);
}

/// 行の高さとの差を上下に分ける。
#[test]
fn line_height_centers_the_text() {
	let mut tall = paragraph(&["a"]);

	tall.spans[0].style.line_height = Some(20.0);
	let layout = layout(&tall, None);

	assert_eq!((layout.baseline(), layout.size().height), (13.0, 20.0));
}

/// キャレットの位置と、そこを指した点が対応する。
#[test]
fn caret_and_hit_testing_agree() {
	let layout = layout(&paragraph(&["日本", "ab 語"]), Some(30.0));

	for offset in [0, 3, 6, 7, 9, 12] {
		let caret = layout.caret(offset);
		let point = Point {
			x: caret.x,
			y: caret.y + 1.0,
		};

		assert_eq!(layout.offset_at(point), offset, "{caret:?}");
	}

	assert_eq!(layout.offset_at(Point { x: 14.0, y: 1.0 }), 3);
	assert_eq!(layout.offset_at(Point { x: 16.0, y: 1.0 }), 6);
}

/// 合成した絵文字の途中には止まらない。
#[test]
fn hit_testing_keeps_emoji_whole() {
	let family = "👨‍👩‍👧";
	let layout = layout(&paragraph(&[family]), None);

	for x in [0.0, 12.0, 26.0, 49.0] {
		let offset = layout.offset_at(Point { x, y: 1.0 });

		assert!(offset == 0 || offset == family.len());
	}
}

/// 選択範囲を行ごとの矩形にする。
#[test]
fn selection_covers_each_line() {
	let layout = layout(&paragraph(&["aaa bbb ccc"]), Some(36.0));
	let rects = layout.selection(4..10);

	assert_eq!(rects.len(), 2);
	assert_eq!((rects[0].x, rects[0].width), (20.0, 15.0));
	assert_eq!((rects[1].x, rects[1].width, rects[1].y), (0.0, 10.0, 10.0));
	assert!(layout.selection(3..3).is_empty());
}

/// タブは空白 8 つ分の間隔の位置へ進み、折り返すと新しい行の始まりから数える。
#[test]
fn tabs_reach_the_next_stop() {
	let placed = layout(&paragraph(&["a\tb\t", "\tc\n\td"]), None);

	for (offset, x) in [(1, 5.0), (2, 40.0), (4, 80.0), (5, 120.0), (8, 40.0)] {
		assert_eq!(placed.caret(offset).x, x, "{offset}");
		assert_eq!(
			placed.offset_at(Point {
				x: x + 0.1,
				y: placed.caret(offset).y + 1.0
			}),
			offset
		);
	}

	assert_eq!(placed.size().width, 125.0);
	// 次の区切りが空白の半分より近ければ、その次まで進む。
	assert_eq!(ruvo_platform::TabSize::default().end(39.0, 5.0, 0.0), 80.0);
	assert_eq!(ruvo_platform::TabSize::default().end(35.0, 5.0, 0.0), 40.0);
	assert_eq!(ruvo_platform::TabSize::default().end(0.0, 5.0, 1.0), 48.0);

	let wrapped = layout(&paragraph(&["aaaa bb\tcc"]), Some(48.0));

	assert_eq!((wrapped.caret(5).y, wrapped.caret(8).y), (0.0, 10.0));
	assert_eq!(wrapped.caret(8).x, 0.0);
}

/// 複数行では、収まらない行だけを省略する。
#[test]
fn truncates_each_line() {
	let mut lines = paragraph(&["abcdefgh\nab\n\tabcd"]);

	(lines.wrap, lines.ellipsis) = (false, true);
	let texts: Vec<String> = (runs(&*layout(&lines, Some(30.0))).into_iter())
		.map(|run| run.0)
		.collect();

	assert_eq!(texts, ["abcd", "…", "ab", "…"]);
}

/// 両端揃えでも、行数で切った行の「…」は残る。
#[test]
fn justified_clamp_keeps_the_ellipsis() {
	let mut paragraph = paragraph(&["aa bb cccccccccccc dd"]);

	paragraph.align = TextAlign::Justify;
	paragraph.ellipsis = true;
	paragraph.max_lines = Some(1);

	let drawn = runs(&*layout(&paragraph, Some(50.0)));

	assert!(drawn.iter().any(|run| run.0 == "…"), "{drawn:?}");
}

/// 文中の要素の余白は幅を増やし、改行できる所を変えない。
#[test]
fn inline_boxes_take_space() {
	let mut boxed = paragraph(&["aa ", "bb", ", cc"]);

	boxed.boxes = vec![InlineBox {
		range: 3..5,
		parent: None,
		before: 10.0,
		after: 10.0,
		style: boxed.spans[0].style.clone(),
		align: InlineAlign::Raise(4.0),
	}];
	boxed.tabs.style = Some(boxed.spans[0].style.clone());

	let wide = layout(&boxed, None);

	assert_eq!(
		runs(&*wide),
		[
			("aa ".into(), 0.0, 12.0),
			("bb".into(), 25.0, 8.0),
			(", cc".into(), 45.0, 12.0)
		]
	);
	assert_eq!((wide.size().width, wide.size().height), (65.0, 14.0));
	assert_eq!(
		wide.boxes(),
		[BoxPart {
			index: 0,
			rect: ruvo_platform::Rect::new(15.0, 0.0, 30.0, 10.0),
			starts: true,
			ends: true,
		}]
	);

	let narrow: Vec<String> = runs(&*layout(&boxed, Some(40.0)))
		.into_iter()
		.map(|run| run.0)
		.collect();

	assert_eq!(narrow, ["aa", "bb", ",", "cc"]);
}

/// 行の端にそろえる要素は、ほかの部分で決まった行の高さを使う。
#[test]
fn inline_boxes_reach_line_edges() {
	let mut boxed = paragraph(&["a", "b"]);
	let mut large = boxed.spans[0].style.clone();

	large.size = 20.0;
	boxed.tabs.style = Some(large);
	boxed.boxes = vec![InlineBox {
		range: 1..2,
		parent: None,
		before: 0.0,
		after: 0.0,
		style: boxed.spans[0].style.clone(),
		align: InlineAlign::Top,
	}];

	let top = layout(&boxed, None);

	boxed.boxes[0].align = InlineAlign::Bottom;

	let bottom = layout(&boxed, None);

	assert_eq!(top.size().height, 20.0);
	assert_eq!(
		(top.boxes()[0].rect.y, bottom.boxes()[0].rect.y),
		(0.0, 10.0)
	);
}

/// 右から左へ書く段落は、最初の文字の種類によらず右端から並べる。
#[test]
fn right_to_left_paragraphs_start_at_the_right() {
	let at = |text: &str, rtl: bool, align: TextAlign| {
		let mut value = paragraph(&[text]);

		value.rtl = rtl;
		value.align = align;
		let layout = layout(&value, Some(100.0));
		let left = (runs(&*layout).iter())
			.map(|run| run.1)
			.fold(f32::MAX, f32::min);

		(left, left + layout.size().width)
	};

	for text in ["\u{05d0}\u{05d1}", "ab"] {
		assert_eq!(at(text, true, TextAlign::Start).1, 100.0, "{text}");
		assert_eq!(at(text, true, TextAlign::End).0, 0.0, "{text}");
	}

	// 向きの指定がなければ、文字に合わせる。
	assert_eq!(at("\u{05d0}\u{05d1}", false, TextAlign::Start).1, 100.0);
	assert_eq!(at("ab", false, TextAlign::Start).0, 0.0);
}

/// 左から右へ書く語で始まっても、続く語は左に置く。空の段落のキャレットも右端に置く。
#[test]
fn right_to_left_paragraphs_order_mixed_words() {
	let mut value = paragraph(&["ab \u{05d0}\u{05d1}"]);

	value.rtl = true;
	let layout_mixed = layout(&value, Some(100.0));
	let found = runs(&*layout_mixed);
	let x = |part: &str| found.iter().find(|run| run.0.contains(part)).unwrap().1;

	assert!(x("\u{05d0}") < x("ab"));

	value.spans[0].text.clear();
	assert_eq!(layout(&value, Some(100.0)).caret(0).x, 100.0);
}

/// 右から左へ書くまとまりの端の空白を、ブラウザが行末の空白として反対側へ動かさないようにする。
#[test]
fn right_to_left_runs_keep_their_spaces_inside() {
	let found = layout(&paragraph(&["\u{05d0} ab"]), None);
	let found = runs(&*found);

	assert_eq!(found[0].0, "\u{2067}\u{05d0} \u{2069}\u{200e}");
	assert_eq!(found[1].0, "ab");
}
