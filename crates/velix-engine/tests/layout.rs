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
