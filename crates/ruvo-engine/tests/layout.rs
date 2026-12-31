//! CSSと要素の組み合わせごとに、置かれた位置を確認する。

mod common;

use common::App;

/// `#0` が根、`#1` から順に子になる画面を作り、色の付いた子の位置を返す。
fn place(root: &str, children: &[&str]) -> Vec<[f32; 4]> {
	let mut ops = String::from("['create',1,'view'],['prop',1,'class','root'],['root',1]");
	let mut css = format!(".root{{{root}}} .item{{background:red}}");

	for (index, style) in children.iter().enumerate() {
		let id = index + 2;

		ops += &format!(
			",['create',{id},'view'],['prop',{id},'class','item c{id}'],['insert',1,{id},null]"
		);
		css += &format!(".c{id}{{{style}}}");
	}

	App::with_ops(&ops, &css).boxes()
}

const BOX: &str = "width:50px;height:20px";

/// 主軸の揃え方と間隔を確認する。
#[test]
fn main_axis_alignment() {
	let x = |justify: &str| {
		let root = format!("display:flex;align-items:flex-start;justify-content:{justify}");
		let boxes = place(&root, &[BOX, BOX]);

		(boxes[0][0], boxes[1][0])
	};

	assert_eq!(x("flex-start"), (0.0, 50.0));
	assert_eq!(x("flex-end"), (300.0, 350.0));
	assert_eq!(x("center"), (150.0, 200.0));
	assert_eq!(x("space-between"), (0.0, 350.0));
	assert_eq!(x("space-around"), (75.0, 275.0));
	assert_eq!(x("space-evenly"), (100.0, 250.0));
	let boxes = place(
		"display:flex;gap:10px;flex-direction:row-reverse",
		&[BOX, BOX],
	);

	assert_eq!((boxes[0][0], boxes[1][0]), (350.0, 290.0));
}

/// 伸び縮みと、最小、最大の制限を確認する。
#[test]
fn items_grow_and_shrink() {
	let widths = |children: &[&str]| -> Vec<f32> {
		let boxes = place("display:flex", children);

		boxes.iter().map(|rect| rect[2]).collect()
	};

	assert_eq!(widths(&["flex:1", "flex:3"]), [100.0, 300.0]);
	assert_eq!(
		widths(&["width:100px;flex-grow:1", "width:200px"]),
		[200.0, 200.0]
	);
	assert_eq!(widths(&["flex:1;max-width:50px", "flex:1"]), [50.0, 350.0]);
	assert_eq!(widths(&["width:300px", "width:300px"]), [200.0, 200.0]);
	assert_eq!(
		widths(&["width:300px;flex-shrink:0", "width:300px"]),
		[300.0, 100.0]
	);
	assert_eq!(
		widths(&["width:300px;min-width:250px", "width:300px"]),
		[250.0, 150.0]
	);
}

/// 交差軸の揃え方を確認する。
#[test]
fn cross_axis_alignment() {
	let root = "display:flex;height:100%";
	let boxes = place(
		root,
		&[
			"width:10px",
			"width:10px;height:20px;align-self:center",
			"width:10px;height:20px;align-self:flex-end",
			"width:10px;height:20px;margin:auto 0",
		],
	);

	assert_eq!(boxes[0], [0.0, 0.0, 10.0, 300.0]);
	assert_eq!(boxes[1][1], 140.0);
	assert_eq!(boxes[2][1], 280.0);
	assert_eq!(boxes[3][1], 140.0);
}

/// 縦に並べたときの、残りの高さと割合の計算を確認する。
#[test]
fn columns_fill_the_height() {
	let boxes = place(
		"padding:10px;gap:5px",
		&["height:20px", "flex:1", "height:10%"],
	);

	assert_eq!(boxes[0], [10.0, 10.0, 380.0, 20.0]);
	assert_eq!(boxes[1], [10.0, 35.0, 380.0, 222.0]);
	assert_eq!(boxes[2], [10.0, 262.0, 380.0, 28.0]);
}

/// 折り返しと、行の間隔を確認する。
#[test]
fn rows_wrap() {
	let item = "width:150px;height:20px";
	let root = "display:flex;flex-wrap:wrap;gap:10px;align-content:flex-start";
	let boxes = place(root, &[item, item, item]);

	assert_eq!(boxes[1], [160.0, 0.0, 150.0, 20.0]);
	assert_eq!(boxes[2], [0.0, 30.0, 150.0, 20.0]);
}

/// 絶対配置の基準と、辺からの距離を確認する。
#[test]
fn absolute_boxes_use_their_insets() {
	let boxes = place(
		"position:relative",
		&[
			"position:absolute;inset:10px 20px",
			"position:absolute;right:5px;bottom:5px;width:50px;height:20px",
			"position:absolute;inset:0;margin:auto;width:100px;height:100px",
			"position:absolute;left:50%;width:10px;height:10px",
			"height:30px",
		],
	);

	// 配置された要素は、そうでない兄弟より手前に描く。
	assert_eq!(boxes[0], [0.0, 0.0, 400.0, 30.0]);
	assert_eq!(boxes[1], [20.0, 10.0, 360.0, 280.0]);
	assert_eq!(boxes[2], [345.0, 275.0, 50.0, 20.0]);
	assert_eq!(boxes[3], [150.0, 100.0, 100.0, 100.0]);
	assert_eq!(boxes[4], [200.0, 0.0, 10.0, 10.0]);
}

/// 文字の折り返しに合わせて、要素の高さが決まることを確認する。
#[test]
fn text_wraps_to_the_available_width() {
	let ops = "['create',1,'view'],['prop',1,'class','root'],['root',1],
		['create',2,'text'],['prop',2,'class','t'],['text',3,'aaaa bbbb'],['text',4,' cccc'],
		['insert',2,3,null],['insert',2,4,null],['insert',1,2,null]";
	let css = ".root{align-items:flex-start} .t{background:red;padding:5px;max-width:100px}";
	let mut app = App::with_ops(ops, css);

	assert_eq!(app.boxes(), [[0.0, 0.0, 100.0, 50.0]]);
	assert_eq!(app.texts(), ["aaaa bbbb", "cccc"]);
	let mut app = App::with_ops(ops, &css.replace("max-width:100px", ""));

	assert_eq!(app.boxes(), [[0.0, 0.0, 150.0, 30.0]]);
}

/// `min-height` で伸びた親の中で、`flex: 1` の子が残りを埋めることを確認する。
#[test]
fn grow_inside_min_height() {
	let ops = "['create',1,'view'],['root',1],['create',2,'view'],['prop',2,'class','p'],
		['insert',1,2,null],['create',3,'view'],['prop',3,'class','c'],['insert',2,3,null]";
	let css = ".p{min-height:200px} .c{flex:1;background:red}";

	assert_eq!(App::with_ops(ops, css).boxes(), [[0.0, 0.0, 400.0, 200.0]]);
}

/// 伸ばした子にも、交差軸の最小と最大が効くことを確認する。
#[test]
fn stretched_items_respect_their_limits() {
	let column = place(
		"",
		&["height:10px;max-width:100px", "height:10px;max-width:50%"],
	);

	assert_eq!(column[0], [0.0, 0.0, 100.0, 10.0]);
	assert_eq!(column[1], [0.0, 10.0, 200.0, 10.0]);
	let row = place(
		"flex-direction:row",
		&["width:10px;max-height:40px", "width:10px;min-height:320px"],
	);

	assert_eq!(row[0], [0.0, 0.0, 10.0, 40.0]);
	assert_eq!(row[1], [10.0, 0.0, 10.0, 320.0]);
}

/// `display: block` の中では、子が伸び縮みしないことを確認する。
#[test]
fn block_children_keep_their_height() {
	let boxes = place("display:block", &["height:200px", "height:200px"]);

	assert_eq!(boxes[0], [0.0, 0.0, 400.0, 200.0]);
	assert_eq!(boxes[1], [0.0, 200.0, 400.0, 200.0]);
	let boxes = place("display:block", &["height:20px;flex-grow:1"]);

	assert_eq!(boxes[0], [0.0, 0.0, 400.0, 20.0]);
}

/// 高さの指定がない要素の高さを、幅と縦横比から決めることを確認する。
#[test]
fn aspect_ratio_sets_the_height() {
	let row = "display:flex;flex-direction:row";
	let ratio = "aspect-ratio:2";

	assert_eq!(
		place("flex-direction:column", &[ratio])[0],
		[0.0, 0.0, 400.0, 200.0]
	);
	assert_eq!(
		place("flex-direction:column", &["width:50%;aspect-ratio:2"])[0],
		[0.0, 0.0, 200.0, 100.0]
	);
	assert_eq!(
		place(
			&format!("{row};align-items:flex-start"),
			&["width:100px;aspect-ratio:2"]
		)[0],
		[0.0, 0.0, 100.0, 50.0]
	);
	assert_eq!(
		place(
			&format!("{row};align-items:flex-start"),
			&["flex:1;aspect-ratio:2", "flex:1;height:10px"]
		),
		[[0.0, 0.0, 200.0, 100.0], [200.0, 0.0, 200.0, 10.0]]
	);
	assert_eq!(
		place(
			"flex-direction:column",
			&["width:100px;padding:10px;box-sizing:content-box;aspect-ratio:2"]
		)[0],
		[0.0, 0.0, 120.0, 70.0]
	);
	assert_eq!(
		place(
			"flex-direction:column",
			&["width:100px;max-height:30px;aspect-ratio:2"]
		)[0],
		[0.0, 0.0, 100.0, 30.0]
	);
}

/// 並びから外れた要素でも、足りない方の大きさを縦横比から決めることを確認する。
#[test]
fn aspect_ratio_sizes_absolute_boxes() {
	let one = |style: &str| {
		let style = format!("position:absolute;aspect-ratio:2;{style}");

		place("padding-top:10px", &[&style])[0]
	};

	assert_eq!(one("top:20px;width:100px"), [0.0, 20.0, 100.0, 50.0]);
	assert_eq!(
		one("top:20px;left:50px;right:50px"),
		[50.0, 20.0, 300.0, 150.0]
	);
	assert_eq!(
		one("top:20px;bottom:180px;left:5px"),
		[5.0, 20.0, 200.0, 100.0]
	);
}

/// 縦横比より中身が大きいときは、中身が収まる高さにすることを確認する。
#[test]
fn aspect_ratio_never_clips_a_flex_item() {
	let height = |style: &str| {
		let ops = "['create',1,'view'],['root',1],
			['create',2,'view'],['prop',2,'class','box'],['insert',1,2,null],
			['create',3,'view'],['prop',3,'class','content'],['insert',2,3,null]";
		let css = format!(
			".box{{width:100px;aspect-ratio:2;background:red;{style}}}
			.content{{height:80px;flex-shrink:0}}"
		);

		App::with_ops(ops, &css).boxes()[0][3]
	};

	assert_eq!(height(""), 80.0);
	assert_eq!(height("min-height:0"), 50.0);
	assert_eq!(height("overflow:hidden"), 50.0);
}

/// 縦に並べる親の `baseline` は、先頭にそろえることを確認する。
#[test]
fn baseline_in_a_column_aligns_to_the_start() {
	let boxes = place(
		"flex-direction:column;align-items:baseline",
		&["width:10px;height:10px", "width:80px;height:50px"],
	);

	assert_eq!(boxes, [[0.0, 0.0, 10.0, 10.0], [0.0, 10.0, 80.0, 50.0]]);
}

/// 高さが決まらない親の中の `flex: 1` は、中身の高さを保つことを確認する。
#[test]
fn percent_basis_uses_the_content_in_an_auto_height_column() {
	let height = |outer: &str, inner: &str| {
		let ops = "['create',1,'view'],['prop',1,'class','root'],['root',1],
			['create',2,'view'],['prop',2,'class','outer'],['insert',1,2,null],
			['create',3,'view'],['prop',3,'class','inner'],['insert',2,3,null],
			['create',4,'view'],['prop',4,'class','content'],['insert',3,4,null]";
		let css = format!(
			".root{{flex-direction:row;align-items:flex-start}} .outer{{width:100px;{outer}}}
			.inner{{background:red;{inner}}} .content{{height:70px;flex-shrink:0}}"
		);

		App::with_ops(ops, &css).boxes().first().map(|rect| rect[3])
	};

	assert_eq!(height("", "flex:1;overflow:auto"), Some(70.0));
	assert_eq!(height("", "flex:1;overflow:hidden"), Some(70.0));
	assert_eq!(height("", "flex:1;min-height:20px"), Some(70.0));
	assert_eq!(
		height("max-height:40px", "flex:1;overflow:auto"),
		Some(40.0)
	);
	assert_eq!(height("height:50px", "flex:1;overflow:auto"), Some(50.0));
	// 0px は割合ではないので、中身に合わせない。
	assert_eq!(height("", "flex:1 1 0px;min-height:20px"), Some(20.0));
}

/// 縮める量の重みに、余白と枠線を含めないことを確認する。
#[test]
fn shrinking_ignores_padding() {
	let boxes = place(
		"display:flex;flex-direction:row",
		&["width:400px;padding:0 50px", "width:400px"],
	);

	assert_eq!((boxes[0][2], boxes[1][2]), (229.0, 171.0));
}

/// 並べ替えが必要な場合も不要な場合も、同じ order の子は指定順に置く。
#[test]
fn flex_preserves_ties_in_order() {
	let first = "order:-1;width:10px;height:10px";
	let second = "order:1;width:20px;height:10px";
	let third = "order:1;width:30px;height:10px";

	for children in [[first, second, third], [second, first, third]] {
		let mut boxes = place("display:flex", &children);

		boxes.sort_by(|a, b| a[2].total_cmp(&b[2]));
		assert_eq!(
			boxes.iter().map(|b| b[0]).collect::<Vec<_>>(),
			[0.0, 10.0, 30.0]
		);
	}
}

/// ブロックの子に `align-self` と `order` が効かず、左右の余白が `auto` でも幅が残ることを確認する。
#[test]
fn block_children_ignore_flex_properties() {
	let boxes = place(
		"display:block",
		&[
			"align-self:center;height:10px",
			"order:-1;height:20px",
			"margin:0 auto;height:10px",
			"margin:0 auto;height:10px;max-width:100px",
		],
	);

	assert_eq!(boxes[0], [0.0, 0.0, 400.0, 10.0]);
	assert_eq!(boxes[1], [0.0, 10.0, 400.0, 20.0]);
	assert_eq!(boxes[2], [0.0, 30.0, 400.0, 10.0]);
	assert_eq!(boxes[3], [150.0, 40.0, 100.0, 10.0]);
}

/// 逆向きに並べてあふれたときと、逆向きの親の中の絶対配置の、始まりの位置を確認する。
#[test]
fn reversed_columns_start_from_the_right_edge() {
	let tall = "height:200px;flex-shrink:0";
	let boxes = place(
		"flex-direction:column-reverse;justify-content:space-around",
		&[tall, tall],
	);

	assert_eq!((boxes[0][1], boxes[1][1]), (200.0, 0.0));
	let boxes = place(
		"flex-direction:column-reverse",
		&["position:absolute;width:50px;height:20px"],
	);

	assert_eq!(boxes[0], [0.0, 280.0, 50.0, 20.0]);
}

/// 中身で高さが決まった子も、伸び縮みの後は割合の高さの基準になることを確認する。
#[test]
fn percent_heights_use_the_flexed_height() {
	let ops = "['create',1,'view'],['root',1],
		['create',2,'view'],['insert',1,2,null],
		['create',3,'view'],['prop',3,'style','height:50%;flex-shrink:0;background:red'],['insert',2,3,null],
		['create',4,'view'],['prop',4,'style','height:60px;flex-shrink:0'],['insert',2,4,null]";

	assert_eq!(App::with_ops(ops, "").boxes()[0], [0.0, 0.0, 400.0, 30.0]);
}

/// 横に並べる親 `.a` と、その子 `.b` と `.c` を置いた画面の、`.a`、`.b`、`.c` の位置を返す。
fn place_row(css: &str) -> Vec<[f32; 4]> {
	let ops = "['create',1,'view'],['prop',1,'class','r'],['root',1],
		['create',5,'view'],['insert',1,5,null],
		['create',2,'view'],['prop',2,'class','a'],['insert',5,2,null],
		['create',3,'view'],['prop',3,'class','b'],['insert',2,3,null],
		['create',4,'view'],['prop',4,'class','c'],['insert',2,4,null]";
	let css = format!(
		".a{{flex-direction:row;background:red}} .b{{background:red}}
		.c{{width:50px;height:40px;background:red}} {css}"
	);

	App::with_ops(ops, &css).boxes()
}

/// 兄弟の高さまで伸びる子の幅を、その高さと縦横比から決めることを確認する。
#[test]
fn aspect_ratio_uses_the_height_of_siblings() {
	let boxes = place_row(".b{aspect-ratio:1}");

	assert_eq!(boxes[1], [0.0, 0.0, 40.0, 40.0]);
	assert_eq!(boxes[2], [40.0, 0.0, 50.0, 40.0]);
}

/// 中身に合わせる横並びの幅に、伸び縮みできない子の `flex-basis` を使うことを確認する。
#[test]
fn intrinsic_row_width_uses_the_flex_basis() {
	let width = |flex: &str| {
		let css = format!(".a{{align-self:flex-start}} .b{{height:5px;flex:{flex}}}");

		place_row(&css)[0][2]
	};

	assert_eq!(width("0 0 30px"), 80.0);
	assert_eq!(width("1 0 30px"), 80.0);
	assert_eq!(width("1 1 30px"), 50.0);
	assert_eq!(width("0 1 30px"), 50.0);
	assert_eq!(width("0 1 30px;width:60px"), 80.0);
	assert_eq!(width("0 0 30px;min-width:35px"), 85.0);
	assert_eq!(width("0 1 30px;padding:0 20px"), 90.0);
}

/// ブロックの中の `margin: auto` が、縦では0になり、横だけ余りを分けることを確認する。
#[test]
fn block_children_ignore_vertical_auto_margins() {
	let boxes = place(
		"display:block;height:200px",
		&["margin:auto;width:50px;height:10px", "height:10px"],
	);

	assert_eq!(boxes[0], [175.0, 0.0, 50.0, 10.0]);
	assert_eq!(boxes[1], [0.0, 10.0, 400.0, 10.0]);
	// 行に並べる箱では、横の `auto` も0になる。
	let boxes = place(
		"display:block",
		&["display:inline-block;margin:auto;width:50px;height:10px"],
	);

	assert_eq!(boxes[0], [0.0, 0.0, 50.0, 10.0]);
}

/// `start` と `left` が並びの向きに関係なく寄り、`flex-start` は並びの始まりに寄ることを確認する。
#[test]
fn start_and_flex_start_differ_in_reversed_flows() {
	let at = |axis: usize, root: &str, justify: &str| {
		let root = format!("align-items:flex-start;{root};justify-content:{justify}");

		place(&root, &["width:50px;height:50px"])[0][axis]
	};
	let row = |justify: &str| at(0, "flex-direction:row-reverse", justify);
	let column = |justify: &str| at(1, "flex-direction:column-reverse", justify);
	let rtl = |justify: &str| at(0, "flex-direction:row;direction:rtl", justify);

	assert_eq!(["start", "left", "flex-end"].map(row), [0.0; 3]);
	assert_eq!(["end", "right", "flex-start"].map(row), [350.0; 3]);
	assert_eq!(["start", "left", "right", "flex-end"].map(column), [0.0; 4]);
	assert_eq!(["end", "flex-start"].map(column), [250.0; 2]);
	assert_eq!(["left", "end", "flex-end"].map(rtl), [0.0; 3]);
	assert_eq!(["right", "start", "flex-start"].map(rtl), [350.0; 3]);
	assert_eq!(at(1, "flex-direction:column", "right"), 0.0);
	// 絶対配置の、位置の指定がないときも同じ側に寄せる。
	let absolute = "position:absolute;width:50px;height:50px";
	let boxes = place(
		"flex-direction:row-reverse;justify-content:start",
		&[absolute],
	);

	assert_eq!(boxes[0][0], 0.0);
}

/// `align-content` も、行を逆に積むときの `start` と `flex-start` を区別することを確認する。
#[test]
fn align_content_start_ignores_wrap_reverse() {
	let y = |align: &str| {
		let root = format!("flex-direction:row;flex-wrap:wrap-reverse;align-content:{align}");

		place(&root, &[BOX])[0][1]
	};

	assert_eq!((y("start"), y("end")), (0.0, 280.0));
	assert_eq!((y("flex-start"), y("flex-end")), (280.0, 0.0));
	// 縦の揃え方に左右はないので、前の宣言が残る。
	assert_eq!(y("start;align-content:right"), 0.0);
}

/// 係数の合計が1未満でも、止まった子の残りを、最初の余りを基準に配ることを確認する。
#[test]
fn small_flex_factors_share_the_initial_free_space() {
	let widths = |children: [&str; 2]| {
		let boxes = place("flex-direction:row;padding-right:316px", &children);

		boxes.iter().map(|rect| rect[2].round()).collect::<Vec<_>>()
	};

	assert_eq!(widths(["flex:.3", "flex:2;max-width:66px"]), [18.0, 66.0]);
	assert_eq!(widths(["flex:.2", "flex:.3;max-width:10px"]), [17.0, 10.0]);
	assert_eq!(widths(["flex:.25", "flex:.25"]), [21.0, 21.0]);
}

/// 中身に合わせる横並びの幅に、兄弟の高さと縦横比で決まる子の幅が入ることを確認する。
#[test]
fn intrinsic_row_width_includes_the_ratio_of_stretched_children() {
	let boxes = |css: &str| place_row(&format!(".a{{align-self:flex-start}} {css}"));
	let plain = boxes(".b{aspect-ratio:1}");

	assert_eq!(plain[0], [0.0, 0.0, 90.0, 40.0]);
	assert_eq!(plain[1], [0.0, 0.0, 40.0, 40.0]);
	assert_eq!(plain[2], [40.0, 0.0, 50.0, 40.0]);
	assert_eq!(boxes(".b{aspect-ratio:1;max-height:20px}")[0][2], 70.0);
	assert_eq!(boxes(".b{aspect-ratio:1} .a{height:60px}")[0][2], 110.0);
	// 縦横比から決まる幅は、自動の最小の幅にもなる。
	assert_eq!(boxes(".b{aspect-ratio:1;flex:0 0 10px}")[1][2], 40.0);
}

/// 逆向きに並べても、上下左右の余白は指定した側に付く。
#[test]
fn reversed_flows_keep_margins_on_their_sides() {
	let item = format!("{BOX};margin:1px 2px 3px 4px");
	let at = |root: &str| {
		let root = format!("display:flex;align-items:flex-start;{root}");

		place(&root, &[&item, BOX])
			.iter()
			.map(|rect| [rect[0], rect[1]])
			.collect::<Vec<_>>()
	};

	assert_eq!(
		at("flex-direction:row-reverse"),
		[[348.0, 1.0], [294.0, 0.0]]
	);
	assert_eq!(
		at("flex-direction:column-reverse"),
		[[4.0, 277.0], [0.0, 256.0]]
	);
	assert_eq!(at("flex-wrap:wrap-reverse")[0], [4.0, 277.0]);
}

/// 負の余白だけで縮む横並びでも、中身で決まる幅は0より小さくならない。
#[test]
fn intrinsic_row_width_is_never_negative() {
	let width = |css: &str| {
		let base = ".a{align-self:flex-start;padding:6px} .c{display:none}";

		place_row(&format!("{base} .b{{margin-right:-4px;height:10px}} {css}"))[0][2]
	};

	assert_eq!(width(""), 12.0);
	assert_eq!(width(".b{width:10px}"), 18.0);
}

/// 右から左の並びでも、片側だけの `margin: auto` は反対側へ寄せる。値は Chromium と同じ。
#[test]
fn single_auto_margins_push_away_in_rtl() {
	let at = |root: &str, margin: &str| {
		let root = format!("direction:rtl;{root}");
		let item = format!("{BOX};margin:0 6px;{margin}");

		place(&root, &[&item])[0][0]
	};

	for root in [
		"flex-direction:column",
		"display:flex",
		"display:flex;flex-direction:row-reverse",
		"display:grid",
	] {
		assert_eq!(at(root, "margin-left:auto"), 344.0, "{root}");
		assert_eq!(at(root, "margin-right:auto"), 6.0, "{root}");
	}
}

/// `wrap-reverse` では、`start` は上のまま、`flex-start` だけが下になることを確認する。
#[test]
fn wrap_reverse_flips_only_flex_sides() {
	let y = |align: &str| {
		let root = format!("display:flex;flex-wrap:wrap-reverse;align-items:{align}");

		place(&root, &[BOX, "width:50px;height:60px"])[0][1]
	};

	assert_eq!(y("start"), 0.0);
	assert_eq!(y("end"), 280.0);
	assert_eq!(y("flex-start"), 280.0);
	assert_eq!(y("flex-end"), 0.0);
	assert_eq!(y("center"), 140.0);
}

/// `self-start` は、揃える子自身の書字方向に従うことを確認する。
#[test]
fn self_sides_follow_the_item_direction() {
	let x = |align: &str| {
		let child = format!("{BOX};direction:rtl;align-self:{align}");

		place("display:flex;flex-direction:column", &[&child])[0][0]
	};

	assert_eq!(x("start"), 0.0);
	assert_eq!(x("self-start"), 350.0);
	assert_eq!(x("self-end"), 0.0);
}

/// 右から左の向きの親で、絶対配置の子の位置を確認する。
#[test]
fn absolute_children_follow_the_direction() {
	let x = |root: &str, child: &str| {
		let child = format!("position:absolute;{BOX};{child}");

		place(&format!("direction:rtl;{root}"), &[&child])[0][0]
	};

	assert_eq!(x("display:block", ""), 350.0);
	assert_eq!(
		x("display:block;padding-right:10px", "margin-right:5px"),
		335.0
	);
	assert_eq!(x("display:flex", ""), 350.0);
	assert_eq!(x("display:flex;justify-content:flex-end", ""), 0.0);
	assert_eq!(
		x(
			"display:flex;flex-direction:column;align-items:flex-end",
			""
		),
		0.0
	);
	assert_eq!(x("display:block", "left:10px;right:20px"), 330.0);
	assert_eq!(x("display:block", "left:10px"), 10.0);
	assert_eq!(x("display:grid;justify-items:left", ""), 0.0);
}

/// `display: contents` の要素の子を、親の子として並べることを確認する。
#[test]
fn contents_disappear_from_the_layout() {
	let ops = "['create',1,'view'],['prop',1,'class','root'],['root',1],
		['create',2,'view'],['prop',2,'class','c'],['insert',1,2,null],
		['create',3,'view'],['prop',3,'class','a'],['insert',2,3,null],
		['create',4,'view'],['prop',4,'class','a'],['insert',2,4,null],
		['create',5,'view'],['prop',5,'class','a'],['insert',1,5,null]";
	let css = ".root{display:flex} .a{background:red;flex:1;height:10px}
		.c{display:contents;background:blue;padding:20px;opacity:0.5}";

	assert_eq!(
		App::with_ops(ops, css)
			.boxes()
			.iter()
			.map(|rect| (rect[0], rect[1], rect[2]))
			.collect::<Vec<_>>(),
		// 3 等分した 400px を埋めるため、中央の箱は 133px から 267px までを占める。
		[(0.0, 0.0, 133.0), (133.0, 0.0, 134.0), (267.0, 0.0, 133.0)]
	);
}

/// 行に並べた箱の `vertical-align` を確認する。
#[test]
fn inline_boxes_are_aligned_in_the_line() {
	let y = |align: &str| {
		let child = format!("display:inline-block;{BOX};vertical-align:{align}");

		place(
			"display:block",
			&["display:inline-block;width:10px;height:100px", &child],
		)[1][1]
	};

	assert_eq!(y("top"), 0.0);
	assert_eq!(y("bottom"), 80.0);
	assert_eq!(y("baseline"), 80.0);
	assert_eq!(y("30px"), 50.0);
	// 中央は、基線から小文字の高さの半分だけ上。
	assert_eq!(y("middle"), 86.0);
}
