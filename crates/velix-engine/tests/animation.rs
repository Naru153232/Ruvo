//! 実際のサンプルを読み、JS の数値補間と Rust のフレーム処理を一緒に検証する。
mod common;

use common::App;
use std::path::Path;
use velix_compiler::Compiler;
use velix_js_quickjs::QuickJsEngine;
use velix_platform::{Event, JsEngine, Lifecycle, Viewport};

/// 数値の描画結果をアプリの見出しやボタンと区別して読み取る。
fn values<J: JsEngine>(app: &mut App<J>) -> Vec<i32> {
	app.texts()
		.iter()
		.filter_map(|text| text.strip_suffix(" %")?.parse().ok())
		.collect()
}

/// 画面に公開されたボタンの名前から操作する。
fn press<J: JsEngine>(app: &mut App<J>, name: &str) {
	let button = app
		.engine
		.semantics()
		.into_iter()
		.find(|node| node.label == name)
		.unwrap();
	assert!(app.engine.accessibility_activate(button.id));
}

/// 途中での行き過ぎ、背面の停止、最後のフレーム、軽減設定を確かめる。
fn check_motions<J: JsEngine>(js: J) {
	let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/motion");
	let mut compiler = Compiler::new(root, "src/App.tsx");
	let mut app = App::from_js(js);
	app.engine
		.apply_update(compiler.build_all().unwrap().into_update(1));
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	assert_eq!(values(&mut app), [0, 0]);
	press(&mut app, "再生");
	app.advance(320.0);
	let midway = values(&mut app);
	assert!((62..=66).contains(&midway[0]), "{midway:?}");
	assert!(midway[1] > 100, "{midway:?}");
	app.engine.handle(Event::Lifecycle(Lifecycle::Background));
	app.advance(10_000.0);
	assert_eq!(values(&mut app), midway);
	app.engine.handle(Event::Lifecycle(Lifecycle::Active));
	app.advance(100.0);
	assert!(values(&mut app)[0] < 100);
	app.advance(3000.0);
	assert_eq!(values(&mut app), [100, 100]);
	app.record.borrow_mut().frame_requested = false;
	app.advance(16.0);
	assert!(!app.record.borrow().frame_requested);
	press(&mut app, "リセット");
	assert_eq!(values(&mut app), [0, 0]);
	let mut viewport = Viewport::new(390.0, 844.0, 2.0);
	viewport.reduced_motion = true;
	app.engine.handle(Event::Viewport(viewport));
	press(&mut app, "再生");
	assert_eq!(values(&mut app), [100, 100]);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}

/// QuickJS のフレームごとにアプリの状態を更新する。
#[test]
fn animation_quickjs() {
	check_motions(QuickJsEngine::new().unwrap());
}

/// Apple の JS エンジンでも同じ時計と描画を確認する。
#[cfg(target_vendor = "apple")]
#[test]
fn animation_javascriptcore() {
	check_motions(velix_js_jsc::JscEngine::new().unwrap());
}
