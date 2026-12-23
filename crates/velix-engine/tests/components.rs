//! SDK の部品が使う既定のクラスについて、置かれた位置を確認する。

mod common;

use common::App;
use velix_platform::{Event, Insets, Viewport};

/// 根の下に `class` を持つ要素を順に置き、色の付いた要素の位置を返す。
fn place(root: &str, children: &[&str], css: &str) -> Vec<[f32; 4]> {
	let mut ops = format!("['create',1,'view'],['prop',1,'class','{root}'],['root',1]");
	for (index, class) in children.iter().enumerate() {
		let id = index + 2;
		ops += &format!(
			",['create',{id},'view'],['prop',{id},'class','{class}'],['insert',1,{id},null]"
		);
	}
	App::with_ops(&ops, &format!(".item{{background:red;flex-shrink:0}}{css}")).boxes()
}

/// Row は横に並べ、Spacer は残りの幅を使う。
#[test]
fn row_and_spacer() {
	let css = ".item{width:50px;height:20px}";
	let boxes = place("velix-row", &["item", "velix-spacer", "item"], css);
	assert_eq!(boxes, [[0.0, 0.0, 50.0, 20.0], [350.0, 0.0, 50.0, 20.0]]);
}

/// Divider は並びの向きに直交する 1px の線になる。
#[test]
fn divider_follows_the_direction() {
	// 根の要素は画面全体の高さになる。
	let column = place("", &["velix-divider"], "");
	assert_eq!(column, [[0.0, 0.0, 400.0, 1.0]]);
	let row = place("velix-row", &["velix-divider"], "");
	assert_eq!(row, [[0.0, 0.0, 1.0, 300.0]]);
}

/// ScrollView の子は縮まず、横向きにもできる。
#[test]
fn scroll_view_keeps_child_sizes() {
	let ops = "['create',1,'view'],['prop',1,'class','velix-scroll-view root'],['root',1],\
		['create',2,'view'],['prop',2,'class','a'],['insert',1,2,null],\
		['create',3,'view'],['prop',3,'class','a'],['insert',1,3,null]";
	let css = ".root{height:100px}.a{height:80px;width:300px;background:red}";
	let column = App::with_ops(ops, css).boxes();
	assert_eq!([column[0][3], column[1][1]], [80.0, 80.0]);
	let row = ops.replace(
		"velix-scroll-view root",
		"velix-scroll-view velix-horizontal root",
	);
	let row = App::with_ops(&row, css).boxes();
	assert_eq!([row[0][2], row[1][0]], [300.0, 300.0]);
}

/// Container は最大幅を超えず、左右の中央に置く。
#[test]
fn container_is_centered() {
	let css = ".velix-container{max-width:100px;height:20px;background:red}";
	let boxes = place("", &["velix-container"], css);
	assert_eq!(boxes, [[150.0, 0.0, 100.0, 20.0]]);
}

/// SafeArea は画面の切り欠きなどの分だけ内側に置く。
#[test]
fn safe_area_follows_insets() {
	let ops = "['create',1,'view'],['prop',1,'class','velix-safe-area'],['root',1],\
		['create',2,'view'],['prop',2,'class','a'],['insert',1,2,null]";
	let mut app = App::with_ops(ops, ".a{height:20px;background:red}");
	let mut viewport = Viewport::new(400.0, 300.0, 1.0);
	viewport.safe_area = Insets {
		top: 40.0,
		right: 10.0,
		bottom: 30.0,
		left: 5.0,
	};
	app.engine.handle(Event::Viewport(viewport));
	assert_eq!(app.boxes(), [[5.0, 40.0, 385.0, 20.0]]);
}
