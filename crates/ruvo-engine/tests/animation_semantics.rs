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

/// 親の遠近や視点が動くと、子自身の変形が一定でも読み上げ位置と幅が変わる。
#[test]
fn tracks_parent_perspective_and_origin() {
	let ops = r#"
		["create", 1, "view"], ["root", 1],
		["create", 2, "view"], ["insert", 1, 2, null], ["prop", 2, "class", "stage"],
		["create", 3, "text"], ["insert", 2, 3, null],
		["text", 4, "奥行き"], ["insert", 3, 4, null]
	"#;

	for (name, width) in [("distance", 56.0), ("origin", 84.0)] {
		let css = format!(
			".stage {{ position: relative; width: 200px; height: 100px;
				perspective: 200px; perspective-origin: 0 0; animation: {name} 1s linear }}
			text {{ position: absolute; left: 60px; width: 42px; height: 25px;
				transform: translateZ(100px) }}
			@keyframes distance {{ from {{ perspective: 200px }} to {{ perspective: 600px }} }}
			@keyframes origin {{ from {{ perspective-origin: 0 0 }}
				to {{ perspective-origin: 80px 0 }} }}"
		);
		let mut app = App::with_ops(ops, &css);
		let initial = app.engine.semantics()[0].bounds;

		assert_eq!((initial.x, initial.width), (120.0, 84.0));
		app.advance(500.0);
		assert!(!app.engine.keeps_semantics(), "{name}");

		let moved = app.engine.semantics()[0].bounds;

		assert!((moved.x - 80.0).abs() < 0.01, "{name}: {moved:?}");
		assert!((moved.width - width).abs() < 0.01, "{name}: {moved:?}");
	}
}

/// 奥行きを共有する親子の変形は、平面に戻す前に打ち消し合う。
#[test]
fn projects_shared_depth_once() {
	let ops = r#"
		["create", 1, "view"], ["root", 1], ["prop", 1, "class", "stage"],
		["create", 2, "view"], ["insert", 1, 2, null], ["prop", 2, "class", "plane"],
		["create", 3, "text"], ["insert", 2, 3, null],
		["text", 4, "奥行き"], ["insert", 3, 4, null]
	"#;
	let css = ".stage { perspective: 200px; perspective-origin: 0 0 }
		.plane { position: relative; width: 200px; height: 100px;
			transform: translateZ(-100px); transform-style: preserve-3d }
		text { position: absolute; left: 60px; width: 42px; height: 25px;
			transform: translateZ(100px) }";

	for (extra, expected) in [("", (60.0, 42.0)), (".plane{opacity:0.5}", (40.0, 28.0))] {
		let app = App::with_ops(ops, &format!("{css}{extra}"));
		let rect = app.engine.semantics()[0].bounds;

		assert_eq!((rect.x, rect.width), expected);
	}

	// 平面にまとめた次のフレームからは、さらに外側の遠近は子の奥行きに効かない。
	let fade = ".plane { transform: none; animation: fade 1s linear }
		@keyframes fade { from { opacity: 1 } to { opacity: 0.5 } }";
	let mut app = App::with_ops(ops, &format!("{css}{fade}"));

	assert_eq!(app.engine.semantics()[0].bounds.x, 120.0);
	app.advance(250.0);
	assert!(!app.engine.keeps_semantics());
	assert_eq!(app.engine.semantics()[0].bounds.x, 60.0);
	app.advance(250.0);
	assert!(app.engine.keeps_semantics());
}
