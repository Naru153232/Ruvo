//! 色や装飾だけの再生中も、文字の移動とアプリからの変更は読み上げ先に伝える。

mod common;

use common::{App, module};

const CSS: &str = ".tile { width: 60px; height: 20px; animation: move 1s linear infinite }
	@keyframes move { from { transform: translateX(0px) } to { transform: translateX(80px) } }
	@keyframes tint { from { opacity: 1 } to { opacity: 0.2 } }
	@keyframes size { from { height: 20px } to { height: 40px } }";

/// 文字と、動く入れ物を置く。キーで文字を差し替える。
fn moving(name: &str, parent: u64, extra: &str) -> App {
	let mut app = App::new();
	let code = format!(
		r#"
		const v = globalThis.__ruvo;
		v.commit([
			["create", 1, "view"], ["root", 1],
			["create", 2, "view"], ["prop", 2, "class", "tile"], ["insert", 1, 2, null],
			["create", 3, "text"], ["text", 4, "最初"], ["insert", 3, 4, null],
			["insert", {parent}, 3, null], {extra}
		]);
		v.onEvent((id, type) => {{
			if (type === "keydown") v.commit([["setText", 4, "変更後"]]);
		}});
	"#
	);

	app.update(
		vec![module("src/App.tsx", &code)],
		&format!("{CSS} .tile {{ animation-name: {name} }}"),
	);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	assert!(!app.engine.keeps_semantics());
	app
}

/// 色だけの変化、文字や役割のない装飾の移動では、同じ一覧を使える。
#[test]
fn keeps_only_unchanged_content_and_bounds() {
	for (name, parent) in [("tint", 2), ("move", 1)] {
		let mut app = moving(name, parent, "");
		let initial = app.engine.semantics();

		app.advance(250.0);
		assert!(app.engine.keeps_semantics());
		assert_eq!(initial, app.engine.semantics());
		app.key("x");
		app.engine.frame();
		assert!(!app.engine.keeps_semantics());
		assert_eq!(app.engine.semantics()[0].label, "変更後");

		app.advance(50.0);
		assert!(app.engine.keeps_semantics());
	}
}

/// 子の文字、明示的な役割を持つ要素、配置で動く兄弟の位置は更新する。
#[test]
fn reports_transforms_on_named_elements_and_layout_changes() {
	for (name, parent, extra) in [
		("move", 2, ""),
		(
			"move",
			1,
			r#"["prop", 2, "accessible", true], ["prop", 2, "aria-label", "装飾"]"#,
		),
		("size", 1, ""),
	] {
		let mut app = moving(name, parent, extra);
		let before = app.engine.semantics();

		app.advance(500.0);
		assert!(!app.engine.keeps_semantics(), "{name}, {parent}");
		assert_ne!(before, app.engine.semantics());
	}
}
