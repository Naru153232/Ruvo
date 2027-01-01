//! ブラウザ標準のスクロールに渡した一覧で、全件の更新とまとめて動かした位置を比べる。

mod common;

use common::{App, module};
use ruvo_platform::{PointerKind, PointerPhase};

/// 固定した見出しと、文字の行がスクロールする画面を作る。
fn list(extra: &str, handler: &str) -> App {
	let code = format!(
		r#"
		const v = globalThis.__ruvo;
		const ops = [
			["create", 1, "view"], ["root", 1],
			["create", 2, "text"], ["text", 3, "見出し"], ["insert", 2, 3, null],
			["insert", 1, 2, null], ["create", 4, "view"], ["prop", 4, "class", "list"],
			["insert", 1, 4, null]
		];
		for (let i = 0; i < 100; i++) {{
			const id = 10 + 2 * i;
			ops.push(["create", id, "text"], ["text", id + 1, "行 " + i],
				["insert", id, id + 1, null], ["insert", 4, id, null]);
		}}
		{extra}
		v.commit(ops);
		v.onEvent((id, type) => {{
			if (id === 4 && type === "scroll") {{ {handler} }}
			if (type === "pointerenter") console.log("enter " + id);
		}});
	"#
	);
	let mut app = App::new();

	app.update(
		vec![module("src/App.tsx", &code)],
		".list {height:210px;overflow:auto} .list>text {height:18.25px;flex-shrink:0}
		.list>text:hover {background: orange}",
	);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	let page = app.engine.native_page().unwrap();

	assert_eq!(page.id, 4);
	app.engine.set_native_scroll(Some(page.id));
	app
}

/// 余分を描き足すまでの小さな移動でも、出入りを一度だけ伝え、色を変えた後も索引を使える。
#[test]
fn the_hovered_row_follows_a_stationary_mouse() {
	let mut app = list(
		r#"for (let id = 10; id < 210; id += 2) ops.push(["prop", id, "onPointerEnter", true]);"#,
		"",
	);
	let y = app.engine.semantics()[1].bounds.y + 8.0;

	app.pointer(PointerKind::Mouse, PointerPhase::Move, 4.0, y);
	app.engine.frame();
	app.record.borrow_mut().logs.clear();

	for (top, id) in [(18.25, 12), (36.5, 14), (18.25, 12)] {
		app.engine.native_scroll_to(top);
		assert!(app.engine.native_hover_pending());
		app.engine.frame();
		assert!(
			app.engine
				.native_text_rows(&app.engine.semantics())
				.is_some()
		);
		assert!(!app.engine.native_hover_pending());
		assert_eq!(app.record.borrow().logs, [format!("enter {id}")]);
		app.record.borrow_mut().logs.clear();
	}
}

/// 先頭が画面外へ出ても全部の行を残し、見出しは動かさない。
#[test]
fn moved_rows_match_all_bounds_and_labels() {
	let mut app = list("", "");
	let initial = app.engine.semantics();
	let (range, start) = app.engine.native_text_rows(&initial).unwrap();

	assert_eq!(range, 1..101);
	assert_eq!(initial[0].label, "見出し");
	assert_eq!(initial[100].label, "行 99");

	for top in [15.25, 950.5, 2700.0, 300.75, 0.0] {
		app.engine.native_scroll_to(top);
		let offset = start - app.engine.native_text_position().unwrap();
		let mut expected = initial.clone();

		for node in &mut expected[range.clone()] {
			node.bounds.y += offset;
		}

		assert_eq!(app.engine.semantics(), expected);
	}
}

/// 編集、並べ替え、非表示、読み上げの属性変更を取りこぼさない。
#[test]
fn changes_require_the_regular_update() {
	for extra in [
		r#"ops.push(["create", 300, "input"], ["insert", 1, 300, null]);"#,
		r#"ops.push(["prop", 10, "aria-hidden", true]);"#,
		r#"ops.push(["prop", 10, "role", "button"]);"#,
		r#"ops.push(["prop", 4, "accessibilityOrder", "[]"]);"#,
	] {
		let app = list(extra, "");

		assert!(
			app.engine
				.native_text_rows(&app.engine.semantics())
				.is_none()
		);
	}

	let mut app = list("", r#"v.commit([["setText", 3, "更新"]]);"#);
	let mut nodes = app.engine.semantics();

	nodes.swap(3, 4);
	assert!(app.engine.native_text_rows(&nodes).is_none());
	app.engine.native_scroll_to(90.0);
	assert!(app.engine.native_text_position().is_none());
	app.engine.frame();
	assert_eq!(app.engine.semantics()[0].label, "更新");
}

/// 行の中の複数の要素と、その内側のボタンも同じ量だけ動く。
#[test]
fn nested_content_and_buttons_keep_their_order_and_activation() {
	let mut app = list(
		r#"
		for (let i = 0; i < 70; i++) {
			const id = 300 + 5 * i;
			ops.push(["create", id, "view"], ["create", id + 1, "text"],
				["text", id + 2, "項目 " + i], ["insert", id + 1, id + 2, null],
				["insert", id, id + 1, null], ["create", id + 3, "button"],
				["text", id + 4, "開く " + i], ["insert", id + 3, id + 4, null],
				["insert", id, id + 3, null], ["insert", 4, id, null]);
		}
		"#,
		"",
	);
	let mut initial = app.engine.semantics();
	let (range, start) = app.engine.native_text_rows(&initial).unwrap();

	assert_eq!(range, 1..241);
	assert_eq!(initial[239].label, "項目 69");
	assert!(initial[240].pressable);
	assert_eq!(initial[240].label, "開く 69");
	app.engine.native_scroll_to(2249.5);
	let offset = start - app.engine.native_text_position().unwrap();

	for item in &mut initial[range] {
		item.bounds.y += offset;
	}

	assert_eq!(app.engine.semantics(), initial);
}

/// 少しずつ動かした場合も余白を越えた場合も、ホバーの色は一覧側の更新で反映する。
#[test]
fn only_row_paint_can_reuse_the_page() {
	let mut app = list("", "");
	let mut page = app.engine.native_page().unwrap();
	let y = app.engine.semantics()[1].bounds.y + 8.0;

	app.pointer(PointerKind::Mouse, PointerPhase::Move, 4.0, y);
	app.engine.frame();
	app.engine.native_scroll_to(18.25);
	assert!(app.engine.native_hover_pending());
	page = app.engine.native_recolor(page).unwrap();
	assert_eq!(page.top, 18.25);
	assert!(!app.engine.native_hover_pending());
	app.engine.native_scroll_to(564.0);
	page = app.engine.native_refill(page).unwrap();
	assert_eq!(page.top, 564.0);
	assert_eq!(app.engine.native_text_position(), Some(564.0));
	assert_eq!(app.engine.semantics()[1].bounds.y, y - 8.0 - 564.0);

	let mut app = list("", r#"v.commit([["setText", 3, "見出し変更"]]);"#);
	let page = app.engine.native_page().unwrap();

	app.pointer(PointerKind::Mouse, PointerPhase::Move, 4.0, y);
	app.engine.frame();
	app.engine.native_scroll_to(18.25);
	assert!(app.engine.native_hover_pending());
	assert!(app.engine.native_recolor(page).is_none());
	app.engine.frame();
	assert_eq!(app.engine.semantics()[0].label, "見出し変更");
}

/// 一覧の外の変形と、一覧の末尾の変形では、届く範囲が異なる。
#[test]
fn transformed_descendants_extend_the_scroll_range_only_while_transformed() {
	let mut app = list(
		r#"
		let index = 0;
		const changes = [
			[["prop", 2, "style", "transform: translateX(4px)"]],
			[["prop", 208, "style", "transform: translateY(80px)"]],
			[["prop", 208, "style", null]]
		];
		"#,
		"if (index < changes.length) v.commit(changes[index++]);",
	);
	let initial = app.engine.native_page().unwrap().height;

	for (top, offset) in [(1.0, 0.0), (2.0, 80.0), (3.0, 0.0)] {
		app.engine.native_scroll_to(top);
		app.engine.frame();
		let height = app.engine.native_page().unwrap().height;

		assert_eq!(height, initial + offset);
	}
}
