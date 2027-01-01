//! ブラウザ標準のスクロールに渡した一覧で、全件の更新とまとめて動かした位置を比べる。

mod common;

use common::{App, module};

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
		}});
	"#
	);
	let mut app = App::new();

	app.update(
		vec![module("src/App.tsx", &code)],
		".list {height:210px;overflow:auto} .list>text {height:18.25px;flex-shrink:0}",
	);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	let page = app.engine.native_page().unwrap();

	assert_eq!(page.id, 4);
	app.engine.set_native_scroll(Some(page.id));
	app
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
