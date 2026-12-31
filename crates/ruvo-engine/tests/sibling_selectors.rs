//! 兄弟要素の照合を再利用しても、順序や状態やルールの変更を反映することを調べる。

mod common;

use common::{App, module};
use ruvo_platform::{PointerKind, PointerPhase};

/// 塗った子要素の幅を、表示する順で返す。
fn widths(app: &mut App) -> Vec<f32> {
	app.boxes().iter().map(|rect| rect[2]).collect()
}

/// 命令だけを変えて、同じシートで更新する。
fn change(app: &mut App, ops: &str, css: &str) {
	let code = format!("globalThis.__ruvo.commit([{ops}]);");

	app.update(vec![module("src/App.tsx", &code)], css);
	assert!(app.errors().is_empty());
}

/// 文字列と擬似要素は数えず、非表示の要素も兄弟として数える。順序は番号に依存しない。
#[test]
fn positions_follow_tree_order_and_ignore_generated_content() {
	let css = "
		.list::before, .list::after { content: '印' }
		.gap { display: none }
		.row { width: 5px; height: 10px; background: red }
		.row:first-child { width: 11px }
		.seed + .row { width: 22px }
		.seed + .gap + .row:nth-child(3):nth-last-child(2) { width: 33px }
		:is(.list > .seed ~ .gap ~ .row):last-child { width: 44px }
	";
	let mut app = App::with_ops(
		"['create',1,'view'], ['prop',1,'class','list'], ['root',1],
		['create',9,'view'], ['prop',9,'class','row seed'], ['insert',1,9,null],
		['text',4,''], ['insert',1,4,null],
		['create',6,'view'], ['prop',6,'class','gap'], ['insert',1,6,null],
		['create',2,'view'], ['prop',2,'class','row'], ['insert',1,2,null],
		['create',7,'view'], ['prop',7,'class','row'], ['insert',1,7,null]",
		css,
	);

	assert_eq!(widths(&mut app), [11.0, 33.0, 44.0]);
	change(&mut app, "['remove',6]", css);
	assert_eq!(widths(&mut app), [11.0, 22.0, 5.0]);
	change(&mut app, "['insert',1,7,9]", css);
	assert_eq!(widths(&mut app), [11.0, 5.0, 22.0]);
}

/// 別の親や条件と結果を混ぜず、属性、操作、付け替え、シートの変更ごとに調べ直す。
#[test]
fn matches_are_local_to_each_parent_and_each_pass() {
	let css = "
		.row { width: 5px; height: 10px; background: red }
		.seed ~ .row { width: 10px }
		.missing ~ .row { width: 15px }
		.seed:hover ~ .row { width: 20px }
	";
	let mut app = App::with_ops(
		"['create',1,'view'], ['root',1],
		['create',2,'view'], ['insert',1,2,null],
		['create',3,'view'], ['insert',1,3,null],
		['create',4,'view'], ['prop',4,'class','row seed'], ['insert',2,4,null],
		['create',5,'view'], ['prop',5,'class','row'], ['insert',2,5,null],
		['create',6,'view'], ['prop',6,'class','row'], ['insert',3,6,null],
		['create',7,'view'], ['prop',7,'class','row'], ['insert',3,7,null]",
		css,
	);

	assert_eq!(widths(&mut app), [5.0, 10.0, 5.0, 5.0]);
	app.pointer(PointerKind::Mouse, PointerPhase::Move, 2.0, 2.0);
	assert_eq!(widths(&mut app), [5.0, 20.0, 5.0, 5.0]);
	app.pointer(PointerKind::Mouse, PointerPhase::Move, 100.0, 100.0);
	assert_eq!(widths(&mut app), [5.0, 10.0, 5.0, 5.0]);
	change(&mut app, "['insert',3,4,7]", css);
	assert_eq!(widths(&mut app), [5.0, 5.0, 5.0, 10.0]);
	change(&mut app, "['prop',4,'class','row missing']", css);
	assert_eq!(widths(&mut app), [5.0, 5.0, 5.0, 15.0]);
	app.update(vec![], &css.replace("15px", "25px"));
	assert_eq!(widths(&mut app), [5.0, 5.0, 5.0, 25.0]);
	app.update(vec![], &css.replace(".missing", ".absent"));
	assert_eq!(widths(&mut app), [5.0, 5.0, 5.0, 5.0]);
}

/// 親の押下で継承する値が変わる場合と、入れ子の条件が兄弟に及ぶ場合を調べる。
#[test]
fn press_updates_inherited_values_and_nested_sibling_selectors() {
	let css = "
		.bar { --size: 40px }
		.bar:active { --size: 60px }
		.item { width: var(--size); height: 24px; background: red }
	";
	let mut app = App::with_ops(
		"['create',1,'view'], ['root',1],
		['create',2,'view'], ['prop',2,'class','bar'], ['insert',1,2,null],
		['create',3,'view'], ['prop',3,'class','item'], ['insert',2,3,null],
		['create',4,'view'], ['prop',4,'class','item'], ['insert',2,4,null]",
		css,
	);

	assert_eq!(widths(&mut app), [40.0, 40.0]);
	app.pointer(PointerKind::Mouse, PointerPhase::Down, 5.0, 5.0);
	assert_eq!(widths(&mut app), [60.0, 60.0]);
	app.pointer(PointerKind::Mouse, PointerPhase::Up, 5.0, 5.0);
	assert_eq!(widths(&mut app), [40.0, 40.0]);

	let nested = ".item:where(.item:not(:active) + .item) { width: 80px }";

	app.update(vec![], &format!("{css}{nested}"));
	assert_eq!(widths(&mut app), [40.0, 80.0]);
	app.pointer(PointerKind::Mouse, PointerPhase::Down, 5.0, 5.0);
	assert_eq!(widths(&mut app), [60.0, 60.0]);
	app.pointer(PointerKind::Mouse, PointerPhase::Cancel, 5.0, 5.0);
	assert_eq!(widths(&mut app), [40.0, 80.0]);
}

/// 同じボタンをキーボードで選んでからクリックすると、兄弟側の表示も戻る。
#[test]
fn changing_focus_visibility_updates_siblings() {
	let mut app = App::with_ops(
		"['create',1,'view'], ['root',1], ['create',2,'button'], ['insert',1,2,null],
		['create',3,'view'], ['prop',3,'class','note'], ['insert',1,3,null]",
		"button { width: 40px; height: 36px; background: transparent; outline: none }
		.note { width: 10px; height: 10px; background: red }
		button:focus-visible + .note { width: 20px }",
	);

	assert_eq!(widths(&mut app), [10.0]);
	assert!(app.key("Tab"));
	assert_eq!(widths(&mut app), [20.0]);
	app.click(8.0, 8.0);
	assert_eq!(widths(&mut app), [10.0]);
}
