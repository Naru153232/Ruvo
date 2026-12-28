//! 値の読み取りと、宣言の優先順位を、計算済みのスタイルで確認する。期待する値は Chromium と同じ。

use std::rc::Rc;

use ruvo_engine::css::background::{
	Attachment, BackgroundImage, BackgroundSize, BoxArea, Gradient, Repeat,
};
use ruvo_engine::css::cascade::StyleSet;
use ruvo_engine::css::selector::{Element, State};
use ruvo_engine::css::sheet::{Declaration, is_supported, parse_inline, parse_sheet};
use ruvo_engine::css::style::{Easing, Jump, Outline, PaintStyle, Style};
use ruvo_engine::css::value::Length;
use ruvo_platform::{Color, LinePlace, LineShape, TabSize, Viewport};

/// 根の `view.app` と、その中の `view.a` だけの木。番号は0が根。
#[derive(Clone, Copy)]
struct Item(usize);

impl Element for Item {
	/// どちらも `view` とする。
	fn is_tag(self, tag: &str) -> bool {
		tag == "view"
	}

	/// idは使わない。
	fn has_id(self, _: &str) -> bool {
		false
	}

	/// 根は `app`、中の要素は `a` を持つ。
	fn has_class(self, class: &str) -> bool {
		class == ["app", "a"][self.0]
	}

	/// クラスを順に渡す。
	fn each_class(self, visit: &mut dyn FnMut(&str)) {
		visit(["app", "a"][self.0]);
	}

	/// 属性は使わない。
	fn has_attribute(self, _: &str, _: Option<&str>) -> bool {
		false
	}

	/// 中の要素だけを、指している状態にする。
	fn is_state(self, state: State) -> bool {
		state == State::Hover && self.0 == 1
	}

	/// 親を返す。
	fn parent(self) -> Option<Self> {
		self.0.checked_sub(1).map(Item)
	}

	/// 兄弟はいない。
	fn previous(self) -> Option<Self> {
		None
	}

	/// 兄弟はいない。
	fn siblings(self) -> (usize, usize) {
		(0, 0)
	}
}

/// 指定した画面での `.a` のスタイルを計算する。
fn style_at(css: &str, viewport: &Viewport) -> Style {
	let mut set = StyleSet::default();
	let none: Rc<[Declaration]> = parse_inline("").0;

	set.replace(vec![ruvo_protocol::Style {
		id: "a.css".into(),
		css: css.into(),
	}]);

	let root = set.compute(Item(0), &[], &none, &Style::default(), None, viewport);

	set.compute(Item(1), &[], &none, &root, Some(16.0), viewport)
}

/// `.a` に宣言だけを書いたときのスタイルを計算する。
fn style(declarations: &str) -> Style {
	style_at(
		&format!(".a {{ {declarations} }}"),
		&Viewport::new(600.0, 400.0, 1.0),
	)
}

/// 枠線の幅と種類は、どちらを先に書いても、CSSどおりの幅になることを確認する。
#[test]
fn border_width_needs_a_line_style() {
	for (css, width) in [
		("border-width: 0; border-style: solid", 0.0),
		("border-style: solid; border-width: 0", 0.0),
		("border: 0 solid red", 0.0),
		("border-style: solid", 3.0),
		("border: solid", 3.0),
		("border-width: 8px", 0.0),
		("border-width: 8px; border-style: solid", 8.0),
		("border-style: none; border-width: 8px", 0.0),
		("border: 8px solid; border-style: none", 0.0),
		("border: 8px none; border-style: solid", 8.0),
		("border: 8px solid; border: solid", 3.0),
		("border: 8px solid; border-width: initial", 3.0),
		("border: 8px solid; border: unset", 0.0),
	] {
		assert_eq!(style(css).layout.border, [width; 4], "{css}");
	}

	let mixed = style("border-style: solid none; border-width: 5px");

	assert_eq!(mixed.layout.border, [5.0, 0.0, 5.0, 0.0]);
}

/// 要素名で始まる入れ子のルールと、その前後の宣言が効くことを確認する。
#[test]
fn nested_rules_may_start_with_a_tag() {
	for nested in [
		"view { color: red }",
		"view:hover { color: red }",
		"view.a, view.b { color: red }",
		"view > view, .a { color: red }",
	] {
		let css = format!(".app {{ width: 10px; {nested} height: 20px; }}");
		let sheet = parse_sheet(&css);

		assert!(sheet.warnings.is_empty(), "{css}: {:?}", sheet.warnings);
		assert_eq!(sheet.rules.len(), 3, "{css}");
		assert_eq!(&*sheet.rules[2].declarations[0].name, "height");
	}

	let red = |css| style_at(css, &Viewport::new(600.0, 400.0, 1.0)).color() == RED;

	assert!(red(".app { view:hover { color: red } }"));
	assert!(red(".a { &view { color: red } }"));
	assert!(red(".a { view& { color: red } }"));
	assert!(!red(".a { &text { color: red } }"));
	assert!(
		!parse_sheet(".a { .b view& text& { color: red } &.c view text { } }")
			.rules
			.is_empty()
	);
}

/// 壊れた宣言と、波括弧を含む独自プロパティを、入れ子のルールと間違えないことを確認する。
#[test]
fn broken_declarations_do_not_swallow_rules() {
	let sheet = parse_sheet(".a { color red; width: 5px; --x: { a: b }; view { height: 1px } }");
	let names: Vec<_> = (sheet.rules.iter())
		.flat_map(|rule| rule.declarations.iter().map(|d| d.name.to_string()))
		.collect();

	assert_eq!(names, ["width", "height"], "{:?}", sheet.warnings);
}

const RED: Color = Color::rgba(1.0, 0.0, 0.0, 1.0);

/// 割合と長さを混ぜた `min()` などが、基準の大きさに従うことを確認する。
#[test]
fn math_functions_mix_percentages_and_lengths() {
	for (value, expected) in [
		("min(100%, 600px)", [100.0, 600.0]),
		("max(50%, 300px)", [300.0, 500.0]),
		("clamp(20px, 50%, 70px)", [50.0, 70.0]),
		("clamp(60px, 50%, 700px)", [60.0, 500.0]),
		("min(100% - 20px, 40em, 700px)", [80.0, 640.0]),
		("calc(min(100%, 600px) / 2 + 10px)", [60.0, 310.0]),
		("calc(100% - max(10%, 50px))", [50.0, 900.0]),
		("calc(-1 * min(-50%, -100px))", [100.0, 500.0]),
	] {
		let width = style(&format!("width: {value}")).layout.width.unwrap();

		assert_eq!(
			[100.0, 1000.0].map(|base| width.resolve(base)),
			expected,
			"{value}"
		);
		assert_eq!(width.resolve_maybe(None), None, "{value}");
	}

	assert_eq!(
		style("width: min(50%, 50%)").layout.width,
		Some(Length::percent(0.5))
	);
	assert!(!is_supported("width: min(50%, 2)"));
	assert!(!is_supported("border-width: min(50%, 2px)"));
}

/// 展開できない変数と、展開しても読めない値は、前の宣言でなく `unset` になることを確認する。
#[test]
fn invalid_variables_unset_the_property() {
	let css = "--c: red; width: 50px; width: var(--none)";

	assert_eq!(style(css).layout.width, None);
	assert_eq!(
		style("--c: red; width: 50px; width: var(--c)").layout.width,
		None
	);
	assert_eq!(
		style("width: 50px; width: var(--none, 7px)").layout.width,
		Some(Length::px(7.0))
	);
	let paint = style("background: red; background: var(--none)").paint;

	assert_eq!(paint.background, Color::TRANSPARENT);
	let screen = Viewport::new(600.0, 400.0, 1.0);
	let inherited = style_at(
		".app { color: red } .a { color: blue; color: var(--none) }",
		&screen,
	);

	assert_eq!(inherited.color(), RED);
}

/// 使えるプロパティはどれも、初期値に戻すと何も書かないときと同じになることを確認する。
#[test]
fn every_property_can_be_unset() {
	let plain = style("display: flex");

	for (name, value) in [
		("width", "5px"),
		("max-height", "5px"),
		("aspect-ratio", "2"),
		("box-sizing", "content-box"),
		("margin", "5px"),
		("margin-inline", "5px"),
		("padding-block-start", "5px"),
		("inset", "5px"),
		("left", "5px"),
		("gap", "5px"),
		("flex", "1"),
		("flex-flow", "column wrap"),
		("place-content", "center"),
		("align-self", "center"),
		("order", "2"),
		("overflow", "hidden"),
		("position", "absolute"),
		("container", "x / size"),
		("grid-column", "2 / 3"),
		("grid-row-end", "3"),
		("grid", "auto / 1fr"),
		("border", "2px solid red"),
		("border-top", "2px solid red"),
		("border-radius", "5px"),
		("border-top-left-radius", "5px"),
		("outline", "2px solid red"),
		("background", "linear-gradient(red, blue)"),
		("box-shadow", "1px 1px red"),
		("opacity", "0.5"),
		("transform", "rotate(5deg)"),
		("rotate", "5deg"),
		("transform-origin", "0 0"),
		("z-index", "3"),
		("filter", "blur(2px)"),
		("object-fit", "cover"),
		("tint-color", "red"),
		("text-overflow", "ellipsis"),
		("color", "red"),
		("font-weight", "bold"),
		("line-height", "2"),
		("text-decoration", "underline wavy red 2px"),
		("text-decoration-line", "overline"),
		("text-underline-offset", "3px"),
		("tab-size", "4"),
		("user-select", "none"),
		("visibility", "hidden"),
	] {
		assert_ne!(
			style(&format!("display: flex; {name}: {value}")),
			plain,
			"{name}"
		);

		for keyword in ["initial", "unset", "var(--none)"] {
			let css = format!("display: flex; {name}: {value}; {name}: {keyword}");

			assert_eq!(style(&css), plain, "{css}");
		}
	}

	for name in [
		"transition",
		"transition-duration",
		"animation",
		"animation-name",
		"grid-template-areas",
		"grid-auto-flow",
		"grid-area",
	] {
		assert!(is_supported(&format!("{name}: unset")), "{name}");
	}

	assert!(!is_supported("nothing: unset"));
	assert!(!is_supported("border-nothing: unset"));
}

/// 境界、組み合わせ、読めない条件を含む `@media` の結果を確認する。画面の幅は600、高さは400。
#[test]
fn media_conditions_follow_the_standard() {
	for (condition, expected) in [
		("(width < 600px)", false),
		("(width <= 600px)", true),
		("(width > 600px)", false),
		("(width >= 600px)", true),
		("(width: 600px)", true),
		("(width = 600px)", true),
		("(height: 401px)", false),
		("(100px < width)", true),
		("(600px > width)", false),
		("(100px < width < 600px)", false),
		("(100px < width <= 600px)", true),
		("(700px >= width >= 100px)", true),
		("(100px < width > 200px)", false),
		("(min-width: 700px) or (min-height: 100px)", true),
		("(min-width: 700px) or (min-height: 500px)", false),
		("(min-width: 1px) and (not (min-width: 700px))", true),
		("((min-width: 1px) and (max-width: 700px))", true),
		(
			"(min-width: 1px) and (min-width: 2px) or (width > 0)",
			false,
		),
		("not (min-width: 700px)", true),
		("not screen and (min-width: 700px)", true),
		("not screen", false),
		("print", false),
		("only screen and (min-width: 1px)", true),
		("(nope: 1)", false),
		("not (nope: 1)", false),
		("(nope: 1), screen", true),
		("(nope: 1), print", false),
		("(nope: 1) or (width: 600px)", true),
		("(nope: 1) and (width: 600px)", false),
	] {
		let css = format!("@media {condition} {{ .a {{ color: red }} }}");
		let color = style_at(&css, &Viewport::new(600.0, 400.0, 1.0)).color();

		assert_eq!(color == RED, expected, "{condition}");
		assert_eq!(
			parse_sheet(&css).warnings.is_empty(),
			!condition.contains("nope")
				&& !condition.contains("> 200px")
				&& !condition.contains(") or (width > 0)"),
			"{condition}"
		);
	}
}

/// 最初の背景のグラデーションを取り出す。
fn first_gradient(paint: &PaintStyle) -> Rc<Gradient> {
	match &paint.backgrounds.as_ref().unwrap().images[0] {
		BackgroundImage::Gradient(gradient) => gradient.clone(),
		other => panic!("グラデーションでない: {other:?}"),
	}
}

/// 範囲の外の位置が、詰められずに、範囲の端での色として残ることを確認する。
#[test]
fn gradient_stops_may_be_outside_the_box() {
	let stops = |css: &str| {
		let paint = style(&format!("background: {css}")).paint;

		(first_gradient(&paint).stops_at(100.0, 1.0).into_iter())
			.map(|(at, color)| (at, color.to_rgba8()))
			.collect::<Vec<_>>()
	};
	let (half, white) = ([128, 128, 128, 255], [255; 4]);
	let black = [0, 0, 0, 255];

	assert_eq!(
		stops("linear-gradient(black -100%, white)"),
		[(0.0, half), (1.0, white)]
	);
	assert_eq!(
		stops("linear-gradient(black, white 200%)"),
		[(0.0, black), (1.0, half)]
	);
	assert_eq!(
		stops("linear-gradient(red -50%, black -20%, white -10%)"),
		[(0.0, white), (1.0, white)]
	);
	assert_eq!(
		stops("radial-gradient(black -100%, white 100%, black 200%)"),
		[(0.0, half), (1.0, white), (2.0, black)]
	);
}

/// 輪郭の値を、書く順番に関係なく別々に指定できることを確認する。
#[test]
fn outline_parts_are_independent() {
	let expected = Some(Outline {
		width: 2.0,
		offset: 4.0,
		color: RED,
	});

	for css in [
		"outline: 2px solid red; outline-offset: 4px",
		"outline-offset: 4px; outline: 2px solid red",
		"outline-width: 2px; outline-color: red; outline-offset: 4px; outline-style: solid",
	] {
		assert_eq!(style(css).paint.outline, expected, "{css}");
	}

	for css in [
		"outline: 2px red",
		"outline-width: 5px",
		"outline: 0 solid",
		"outline: none",
	] {
		assert_eq!(style(css).paint.outline, None, "{css}");
	}
}

/// `steps()` の跳ぶ場所を読み、正しくない指定は受け付けないことを確認する。
#[test]
fn steps_read_every_jump_position() {
	for (value, jump) in [
		("steps(3)", Jump::End),
		("steps(3, end)", Jump::End),
		("steps(3, jump-start)", Jump::Start),
		("steps(3, jump-none)", Jump::None),
		("steps(3, jump-both)", Jump::Both),
	] {
		let motion = style(&format!("transition: all 1s {value}")).motion;

		assert_eq!(
			motion.transitions[0].timing.easing,
			Easing::Steps(3, jump),
			"{value}"
		);
	}

	for value in [
		"steps(1, jump-none)",
		"steps(3, middle)",
		"steps(2.5)",
		"steps(0)",
	] {
		assert!(
			!is_supported(&format!("transition-timing-function: {value}")),
			"{value}"
		);
	}
}

/// 極端に大きい値でも、計算済みの長さが有限に収まることを確認する。
#[test]
fn extreme_lengths_are_limited() {
	for value in [
		"1e30px",
		"1e38em",
		"calc(1e30px * 1e30)",
		"1e30%",
		"-1e30px",
	] {
		let margin = style(&format!("margin-left: {value}")).layout.margin[3].unwrap();

		assert!(margin.resolve(1e30).abs() < 1e8, "{value}");
	}

	for scale in ["1e38", "1e38%"] {
		let matrix = style(&format!("scale: {scale}"))
			.paint
			.flat_matrix(1e7, 1e7)
			.unwrap();

		assert!(matrix.0.iter().all(|value| value.is_finite()), "{scale}");
	}
}

/// 新しい書き方の色を含むグラデーションだけを、Oklabで混ぜることを確認する。
#[test]
fn modern_colors_mix_gradients_in_oklab() {
	let middle = |css: &str| {
		let paint = style(&format!("background: linear-gradient({css})")).paint;
		let stops = first_gradient(&paint).stops_at(100.0, 1.0);
		let stop = (stops.iter()).find(|(at, _)| (at - 0.5).abs() < 1e-4);

		stop.map(|(_, color)| color.to_rgba8())
	};

	assert_eq!(middle("red, blue"), None);
	assert_eq!(middle("red, hwb(240 0% 0%)"), None);
	// 値は color-mix(in oklab, red, blue) の結果。
	let [r, g, b, a] = middle("red, oklch(45.201% 0.31321 264.052)").unwrap();

	assert!(
		r.abs_diff(140) <= 1 && g.abs_diff(83) <= 1 && b.abs_diff(162) <= 1,
		"{r} {g} {b}"
	);
	assert_eq!(a, 255);
}

/// `@layer` の順番が、詳細度や書いた順より先に効くことを確認する。
#[test]
fn layers_decide_before_specificity() {
	let viewport = Viewport::new(600.0, 400.0, 1.0);

	for (css, width) in [
		// 後に現れた層が強い。層の外は、どの層よりも強い。
		(
			"@layer a, b; @layer b { .a { width: 1px } } @layer a { view.a.a { width: 2px } }",
			1.0,
		),
		(
			".a { width: 1px } @layer a { view.a.a { width: 2px } }",
			1.0,
		),
		// `!important` では逆になる。
		(
			"@layer a, b; @layer a { .a { width: 1px !important } } @layer b { .a { width: 2px !important } } .a { width: 3px !important }",
			1.0,
		),
		// 層に直接書いたルールは、その中の層より強い。
		(
			"@layer a { .a { width: 1px } @layer b { .a { width: 2px } } }",
			1.0,
		),
		(
			"@layer a.b, c; @layer c { .a { width: 1px } } @layer a { .a { width: 2px } }",
			1.0,
		),
		// 名前のない層は、それぞれ別の層になる。
		(
			"@layer { view.a { width: 2px } } @layer { .a { width: 1px } }",
			1.0,
		),
		// 入れ子の中にも書ける。
		(".a { width: 1px; @layer a { width: 2px } }", 1.0),
		// `revert-layer` は1つ弱い層に、`revert` は既定のスタイルに戻す。
		(
			"@layer a, b; @layer a { .a { width: 1px } } @layer b { .a { width: 2px; width: revert-layer } }",
			1.0,
		),
		(
			"@layer a { .a { width: 1px } } .a { width: revert-layer }",
			1.0,
		),
		(
			"@layer a { .a { --w: 1px } } .a { --w: revert-layer; width: var(--w) }",
			1.0,
		),
	] {
		assert!(parse_sheet(css).warnings.is_empty(), "{css}");
		assert_eq!(
			style_at(css, &viewport).layout.width,
			Some(Length::px(width)),
			"{css}"
		);
	}

	assert_eq!(
		style_at(
			"@layer a { .a { width: 1px } } .a { width: revert }",
			&viewport
		)
		.layout
		.width,
		None
	);
	assert!(
		!parse_sheet("@layer a b { .a { width: 1px } }")
			.warnings
			.is_empty()
	);
	assert!(
		!parse_sheet("@layer a, b { .a { width: 1px } }")
			.warnings
			.is_empty()
	);
}

/// 角丸の横と縦の半径を別に書けることを確認する。
#[test]
fn radii_may_differ_between_axes() {
	let px = Length::px;

	assert_eq!(
		style("border-radius: 1px 2px / 3px 4px 5px").paint.radius,
		[
			[px(1.0), px(3.0)],
			[px(2.0), px(4.0)],
			[px(1.0), px(5.0)],
			[px(2.0), px(4.0)]
		]
	);
	assert_eq!(
		style("border-top-right-radius: 1px 50%").paint.radius[1],
		[px(1.0), Length::percent(0.5)]
	);

	for wrong in ["1px /", "/ 1px", "1px / 2px / 3px", "1px / -2px"] {
		assert!(!is_supported(&format!("border-radius: {wrong}")), "{wrong}");
	}
}

/// Oklab で混ぜる書き方の色を、省略形や `currentColor` を通しても覚えることを確認する。
#[test]
fn colors_remember_how_they_were_written() {
	let wide = style(
		"color: oklch(0.7 0.1 20); border: 1px solid; background: lab(50 10 10); box-shadow: 0 0 1px",
	);

	assert!(wide.text.wide_color && wide.paint.wide_background);
	assert_eq!(wide.paint.wide_border, [true; 4]);
	assert!(wide.paint.shadows[0].wide);

	let plain = style(
		"color: oklch(0.7 0.1 20); border: 1px solid red; background: lab(50 10 10); background: red",
	);

	assert!(!plain.paint.wide_background);
	assert_eq!(plain.paint.wide_border, [false; 4]);
}

/// 文字の線は、色や太さを持ち、子の `none` では消えず、子の文字の色にも従わない。
#[test]
fn text_lines_are_passed_down() {
	let own = style("font-size: 20px; text-decoration: line-through dashed 10% underline");
	let lines = &own.text.font.decorations;

	assert_eq!(
		lines.iter().map(|line| line.place).collect::<Vec<_>>(),
		[LinePlace::Under, LinePlace::Through]
	);
	assert!(lines.iter().all(|line| line.shape == LineShape::Dashed));
	assert_eq!((lines[0].thickness, lines[0].color), (Some(2.0), None));

	let css = ".app { color: red; text-decoration: underline } .a { color: blue; text-decoration: ";
	let child = |value: &str| {
		let style = style_at(
			&format!("{css}{value} }}"),
			&Viewport::new(100.0, 100.0, 1.0),
		);

		style
			.text
			.font
			.decorations
			.iter()
			.map(|line| line.color)
			.collect::<Vec<_>>()
	};
	let red = Some(Color::from_rgba8(255, 0, 0, 255));

	assert_eq!(child("none"), [red]);
	assert_eq!(child("overline"), [red, None]);
	assert_eq!(child("none; display: inline-block"), []);
	assert!(parse_inline("text-decoration: underline underline").1.len() <= 1);
}

/// `background` の一括指定を重なりごとに読み、書いていない値を初期値へ戻す。
#[test]
fn backgrounds_are_read_per_layer() {
	let paint = style(
		"background-attachment: fixed;\
		background: url(a.png) right 10px top / cover space no-repeat content-box,\
			linear-gradient(red, blue) local padding-box border-box red",
	)
	.paint;
	let backgrounds = paint.backgrounds.as_ref().unwrap();
	let [back, front] = &backgrounds.layers().collect::<Vec<_>>()[..] else {
		panic!("重なりは2つ");
	};

	assert_eq!(front.position[0], Length::linear(-10.0, 1.0));
	assert_eq!(front.size, BackgroundSize::Cover);
	assert_eq!(front.repeat, [Repeat::Space, Repeat::Once]);
	assert_eq!(
		(front.origin, front.clip),
		(BoxArea::Content, BoxArea::Content)
	);
	assert_eq!(front.attachment, Attachment::Scroll);
	assert_eq!(
		(back.origin, back.clip),
		(BoxArea::Padding, BoxArea::Border)
	);
	assert_eq!(back.attachment, Attachment::Local);
	assert_eq!(paint.background.to_rgba8(), [255, 0, 0, 255]);

	for wrong in ["red, blue", "url(a.png) red, none", "none / cover cover"] {
		assert!(!is_supported(&format!("background: {wrong}")), "{wrong}");
	}
}

/// タブの幅は、空白の数か長さで決まる。
#[test]
fn tabs_have_a_size() {
	let interval = |css: &str| {
		let style = style(&format!("white-space: pre; {css}"));

		style.text.tab_size
	};

	assert_eq!(interval(""), TabSize::Spaces(8.0));
	assert_eq!(interval("tab-size: 4"), TabSize::Spaces(4.0));
	assert_eq!(interval("tab-size: 30px"), TabSize::Length(30.0));
	assert!(!is_supported("tab-size: -1"));
}
