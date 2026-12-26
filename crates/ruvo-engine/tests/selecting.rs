//! `user-select` による、選べる範囲の違いを確認する。1文字の幅は 10、行の高さは 20 とする。

mod common;

use common::App;
use ruvo_platform::{PointerKind, PointerPhase};

/// 縦に並ぶ3つの段落を作り、マウスを `from` から `to` まで動かして選んだ文字を返す。
fn dragged(css: &str, from: (f32, f32), to: (f32, f32)) -> Option<String> {
	let ops = "['create',1,'view'],['root',1],\
		['create',2,'text'],['prop',2,'class','a'],['text',3,'one two'],['insert',2,3,null],\
		['create',4,'text'],['prop',4,'class','b'],['text',5,'three'],['insert',4,5,null],\
		['create',6,'text'],['prop',6,'class','c'],['text',7,'four'],['insert',6,7,null],\
		['insert',1,2,null],['insert',1,4,null],['insert',1,6,null]";
	let mut app = App::with_ops(ops, css);

	app.engine.frame();
	app.pointer(PointerKind::Mouse, PointerPhase::Down, from.0, from.1);
	app.pointer(PointerKind::Mouse, PointerPhase::Move, to.0, to.1);
	app.pointer(PointerKind::Mouse, PointerPhase::Up, to.0, to.1);
	app.engine.selected_text()
}

/// `none` は飛ばし、`all` は全体を一度に選び、`contain` は外へ広げない。
#[test]
fn user_select_limits_the_range() {
	let whole = ((10.0, 10.0), (20.0, 50.0));
	let select = |css: &str, (from, to): ((f32, f32), (f32, f32))| {
		dragged(css, from, to).unwrap_or_default()
	};

	assert_eq!(select("", whole), "ne two\nthree\nfo");
	assert_eq!(select(".b{user-select:none}", whole), "ne two\nfo");
	assert_eq!(select(".a{user-select:none}", whole), "");
	// 外の点には、中で最も近い文字を選ぶ。
	assert_eq!(select(".a{user-select:contain}", whole), "n");
	assert_eq!(
		select(".a{user-select:contain}", ((10.0, 10.0), (100.0, 50.0))),
		"ne two"
	);
	assert_eq!(
		select(".a{user-select:all}", ((10.0, 10.0), (20.0, 10.0))),
		"one two"
	);
	assert_eq!(select(".c{user-select:all}", whole), "ne two\nthree\nfour");
}
