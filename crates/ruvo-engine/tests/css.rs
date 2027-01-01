//! CSSの解析、詳細度、継承、変数を、公開しているAPIだけで確認する。

use std::rc::Rc;

use ruvo_engine::css::cascade::StyleSet;
use ruvo_engine::css::selector::{Element, State};
use ruvo_engine::css::sheet::{parse_inline, parse_sheet};
use ruvo_engine::css::style::{Direction, Display, Style};
use ruvo_engine::css::value::Length;
use ruvo_platform::{Color, ColorScheme, Viewport};

/// 照合だけに使う小さな木。要素は `tag.class` の形で書く。
struct Tree(Vec<(Option<usize>, &'static str)>);

#[derive(Clone, Copy)]
struct Node<'a>(&'a Tree, usize);

impl Node<'_> {
	/// 同じ親を持つ要素の番号を、並び順に返す。
	fn family(self) -> Vec<usize> {
		let parent = self.0.0[self.1].0;

		(0..self.0.0.len())
			.filter(|index| self.0.0[*index].0 == parent)
			.collect()
	}
}

impl Element for Node<'_> {
	/// 最初の `.` までをタグ名とみなす。
	fn is_tag(self, tag: &str) -> bool {
		self.0.0[self.1].1.split('.').next() == Some(tag)
	}

	/// idは使わない。
	fn has_id(self, _: &str) -> bool {
		false
	}

	/// `.` で区切った残りをクラスとみなす。
	fn has_class(self, class: &str) -> bool {
		self.0.0[self.1].1.split('.').skip(1).any(|c| c == class)
	}

	/// クラスを順に渡す。
	fn each_class(self, visit: &mut dyn FnMut(&str)) {
		self.0.0[self.1].1.split('.').skip(1).for_each(visit);
	}

	/// 属性は使わない。
	fn has_attribute(self, _: &str, _: Option<&str>) -> bool {
		false
	}

	/// テスト用マーカーの付いた要素だけを押下状態とする。
	fn is_state(self, state: State) -> bool {
		state == State::Active && self.has_class("_pressed")
	}

	/// 親を返す。
	fn parent(self) -> Option<Self> {
		self.0.0[self.1].0.map(|index| Node(self.0, index))
	}

	/// 1つ前の兄弟を返す。
	fn previous(self) -> Option<Self> {
		let family = self.family();
		let at = family.iter().position(|index| *index == self.1)?;

		Some(Node(self.0, family[at.checked_sub(1)?]))
	}

	/// 前後の兄弟の数を返す。
	fn siblings(self) -> (usize, usize) {
		let family = self.family();
		let at = family.iter().position(|index| *index == self.1).unwrap();

		(at, family.len() - at - 1)
	}
}

/// 木の最後の要素のスタイルを、祖先から順に計算する。
fn style_of(css: &str, tree: &Tree, viewport: &Viewport, inline: &str) -> Style {
	let mut set = StyleSet::default();
	let warnings = set.replace(vec![ruvo_protocol::Style {
		id: "a.css".into(),
		css: css.into(),
	}]);

	assert_eq!(warnings, Vec::<String>::new());
	let mut path = vec![tree.0.len() - 1];

	while let Some(parent) = tree.0[path[path.len() - 1]].0 {
		path.push(parent);
	}

	let none = parse_inline("").0;
	let inline = parse_inline(inline).0;
	let mut style = Style::default();

	while let Some(index) = path.pop() {
		let inline: &Rc<_> = if path.is_empty() { &inline } else { &none };

		style = set.compute(Node(tree, index), &[], inline, &style, Some(16.0), viewport);
	}

	style
}

/// 画面を固定して計算する。
fn compute(css: &str, tree: &Tree) -> Style {
	style_of(css, tree, &Viewport::new(800.0, 600.0, 1.0), "")
}

/// ルートの中に1つだけ要素がある木を作る。
fn one(node: &'static str) -> Tree {
	Tree(vec![(None, "view"), (Some(0), node)])
}

/// 赤、緑、青のどれかを返す。
fn rgb(style: &Style) -> [u8; 4] {
	style.color().to_rgba8()
}

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

/// 詳細度、順番、`!important`、`style` 属性の優先順位を確認する。
#[test]
fn the_cascade_orders_declarations() {
	let tree = one("text.a.b");

	assert_eq!(rgb(&compute(".a.b{color:red} .a{color:blue}", &tree)), RED);
	assert_eq!(rgb(&compute(".a{color:red} .b{color:blue}", &tree)), BLUE);
	let css = ".a{color:red !important} .a.b{color:blue}";

	assert_eq!(rgb(&compute(css, &tree)), RED);
	let viewport = Viewport::new(1.0, 1.0, 1.0);
	let inline = |css| rgb(&style_of(css, &tree, &viewport, "color: blue"));

	assert_eq!(inline(".a.b{color:red}"), BLUE);
	assert_eq!(inline(".a{color:red !important}"), RED);
}

/// タグと複数のクラスから同じルールを見付けても、宣言の順と詳細度が優先される。
#[test]
fn indexed_selectors_preserve_specificity_and_source_order() {
	let css = "text, .a, .b { color:red } text { color:green } .b { color:blue }";

	assert_eq!(rgb(&compute(css, &one("text"))), [0, 128, 0, 255]);
	assert_eq!(rgb(&compute(css, &one("text.a"))), RED);
	assert_eq!(rgb(&compute(css, &one("text.b.a.b"))), BLUE);
}

/// 優先度が同じ宣言の順と、`em`、`lh`、変数が参照する値を確認する。
#[test]
fn declarations_keep_their_order_with_line_height_and_variables() {
	let tree = one("text.a");
	let css = "view { --space: 2lh; --step: var(--space); line-height: 1.75 }
		.a { padding:var(--step); padding-left:1em; line-height:2; color:red;
			font-size:16px; line-height:1.5 !important; font-size:20px; color:blue }
		.a { line-height:3 }";
	let style = compute(css, &tree);

	assert_eq!(style.text.font.line_height, Some(30.0));
	assert_eq!(
		style.layout.padding.map(|side| side.px),
		[60.0, 60.0, 60.0, 20.0]
	);
	assert_eq!(rgb(&style), BLUE);
}

/// :where() は要素の照合と再計算には参加するが、引数の詳細度は加算しない。
#[test]
fn where_matches_without_specificity() {
	let tree = one("text.a.b");
	let colors = |css| rgb(&compute(css, &tree));

	assert_eq!(colors("text{color:blue} :where(.a.b){color:red}"), BLUE);
	assert_eq!(colors("text{color:blue} :is(.a.b){color:red}"), RED);
	assert_eq!(colors(".a{color:blue} .b:where(.a){color:red}"), RED);
	assert_eq!(colors(".a{color:blue} .b:where(.missing){color:red}"), BLUE);
	let sheet = parse_sheet(":where(#id, :nth-child(2n), .a + .b) { color: red }");

	assert!(sheet.warnings.is_empty());
	let selector = &sheet.rules[0].selectors[0];

	assert_eq!(selector.specificity, (0, 0, 0));
	assert!(selector.depends_on_siblings());
}

/// 結合子と擬似クラスの照合を確認する。
#[test]
fn selectors_match_by_structure() {
	let tree = Tree(vec![
		(None, "view.app"),
		(Some(0), "view.list"),
		(Some(1), "text.item"),
		(Some(1), "text.item"),
		(Some(1), "text.item"),
	]);

	for (selector, matches) in [
		(".app .item", true),
		(".app > .item", false),
		(".list > .item", true),
		(".item + .item", true),
		(".item ~ .item", true),
		(".list + .item", false),
		(".item:last-child", true),
		(".item:first-child", false),
		(".item:nth-child(odd)", true),
		(".item:nth-child(2n)", false),
		(".item:not(.other)", true),
		(":is(.x, .item)", true),
		(":root .item", true),
		("*", true),
	] {
		let color = rgb(&compute(&format!("{selector}{{color:red}}"), &tree));

		assert_eq!(color == RED, matches, "{selector}");
	}
}

/// 変数が継承され、下の要素で上書きでき、`:root` でも定義できることを確認する。
#[test]
fn custom_properties_inherit() {
	let css = ":root{--c:red; --size: calc(2 * 4px)} .a{color:var(--c);padding:var(--size)}";
	let style = compute(css, &one("view.a"));

	assert_eq!(rgb(&style), RED);
	assert_eq!(style.layout.padding, [Length::px(8.0); 4]);
	let style = compute(&format!("{css} .a{{--c:blue}}"), &one("view.a"));

	assert_eq!(rgb(&style), BLUE);
}

/// 文字の値は継承し、箱の値は継承しないことを確認する。
#[test]
fn only_text_properties_inherit() {
	let css = "view{color:red;font-size:20px;line-height:1.5;padding:3px} .a{font-size:2em}";
	let style = compute(css, &one("text.a"));

	assert_eq!(rgb(&style), RED);
	assert_eq!(style.text.font.size, 40.0);
	assert_eq!(style.text.font.line_height, Some(60.0));
	assert_eq!(style.layout.padding, [Length::ZERO; 4]);
}

/// `view` は縦並びで、`display: flex` と書くとCSSどおり横並びになることを確認する。
#[test]
fn view_is_a_column_until_display_flex_is_written() {
	let layout = compute("", &one("view")).layout;

	assert_eq!(
		(layout.display, layout.direction),
		(Display::Flex, Direction::Column)
	);
	assert_eq!(
		compute(".r{display:flex}", &one("view.r")).layout.direction,
		Direction::Row
	);
	let css = ".r{flex-direction:column; display:flex}";

	assert_eq!(
		compute(css, &one("view.r")).layout.direction,
		Direction::Column
	);
}

/// 画面の状態で `@media` の結果が変わることを確認する。
#[test]
fn media_queries_follow_the_viewport() {
	let css = ".a{color:blue} @media (max-width: 500px){.a{color:red}}
		@media (prefers-color-scheme: dark) and (min-width: 600px){.a{color:white}}";
	let color = |viewport: Viewport| rgb(&style_of(css, &one("view.a"), &viewport, ""));

	assert_eq!(color(Viewport::new(400.0, 600.0, 1.0)), RED);
	assert_eq!(color(Viewport::new(800.0, 600.0, 1.0)), BLUE);
	let dark = Viewport {
		color_scheme: ColorScheme::Dark,
		..Viewport::new(800.0, 600.0, 1.0)
	};

	assert_eq!(color(dark), Color::WHITE.to_rgba8());
}

/// 入れ子のルールが、外側のセレクターと組み合わさることを確認する。
#[test]
fn nested_rules_combine_with_the_outer_selector() {
	let css = ".a{color:blue; &.b{color:red} .c{color:red}}";

	assert_eq!(rgb(&compute(css, &one("view.a.b"))), RED);
	assert_eq!(rgb(&compute(css, &one("view.a"))), BLUE);
	let css = ".a{color:blue; @media (min-width:1px){color:red}}";

	assert_eq!(rgb(&compute(css, &one("view.a"))), RED);
}

/// 使えない部分だけが行番号付きの警告になり、残りは効くことを確認する。
#[test]
fn unsupported_css_is_reported_with_its_line() {
	let sheet = parse_sheet(
		".a {\n\tcolor: red;\n\tcolumn-count: 2;\n\twidth: 5banana;\n\theight: var(--h);\n}\n\
		.b::first-line { color: red }\n@font-face { src: none }\n.c { color: blue }",
	);
	let lines: Vec<u32> = sheet.warnings.iter().map(|warning| warning.line).collect();

	assert_eq!(lines, [3, 4, 7, 8], "{:?}", sheet.warnings);
	assert_eq!(sheet.rules.len(), 2);
	assert_eq!(sheet.rules[0].declarations.len(), 2);
}

/// `@keyframes` の位置が昇順に並ぶことを確認する。
#[test]
fn keyframes_are_sorted() {
	let sheet = parse_sheet("@keyframes k { to { opacity: 1 } 0%, 50% { opacity: 0 } }");
	let positions: Vec<f32> = sheet.keyframes[0]
		.frames
		.iter()
		.map(|frame| frame.0)
		.collect();

	assert_eq!(positions, [0.0, 0.5, 1.0]);
}

/// §42 の実ファイルについて色、サイズ、Flexbox、押下前後の値まで照合する。
#[test]
fn counter_styles_match_the_sample() {
	use ruvo_engine::css::style::{Align, Justify, TransformOp};
	const CSS: &str = include_str!("../../../examples/counter/src/App.css");
	let root = compute(CSS, &Tree(vec![(None, "view.container")]));

	assert_eq!(root.paint.background.to_rgba8(), [245, 245, 247, 255]);
	assert_eq!(root.layout.direction, Direction::Column);
	assert_eq!(root.layout.width, Some(Length::percent(1.0)));
	assert_eq!(root.layout.height, Some(Length::percent(1.0)));
	assert_eq!(root.layout.align_items, Align::Center);
	assert_eq!(root.layout.justify_content, Justify::Center);
	assert_eq!(root.layout.row_gap, Length::px(20.0));

	let count = compute(CSS, &one("text.counter"));

	assert_eq!(count.text.font.size, 64.0);
	assert_eq!(rgb(&count), [37, 99, 235, 255]);
	let button = compute(CSS, &one("button.button"));

	assert_eq!(button.layout.width, Some(Length::px(64.0)));
	assert_eq!(button.layout.height, Some(Length::px(56.0)));
	assert_eq!(button.paint.background.to_rgba8(), rgb(&count));
	assert_eq!(button.paint.radius, [[Length::px(16.0); 2]; 4]);
	assert!(button.paint.transform.is_empty());
	assert_eq!(button.motion.transitions[0].timing.duration, 150.0);
	let pressed = compute(CSS, &one("button.button._pressed"));

	assert_eq!(
		pressed.paint.transform,
		[TransformOp::Scale(0.95, 0.95, 1.0)]
	);
	let reset = compute(CSS, &one("button.reset-button._pressed"));

	assert_eq!(reset.paint.opacity, 0.7);
	assert_eq!(reset.motion.transitions[0].timing.duration, 150.0);
	assert_eq!(
		reset.layout.padding,
		[12.0, 24.0, 12.0, 24.0].map(Length::px)
	);
}
