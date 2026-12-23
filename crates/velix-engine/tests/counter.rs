//! 仕様書のカウンターを実際の SDK、コンパイラと JS エンジンで動かして描画命令を確認する。

mod common;

use common::App;
use std::fs;
use velix_compiler::Compiler;
use velix_js_quickjs::QuickJsEngine;
use velix_platform::{Command, Event, JsEngine, Viewport};

const ENTRY: &str = "src/App.tsx";
const STYLE: &str = "src/App.css";
const APP: &str = include_str!("../../../examples/counter/src/App.tsx");
const CSS: &str = include_str!("../../../examples/counter/src/App.css");

/// 固定座標を仮定せず、Rust のレイアウトで決まったラベル上の点を押す。
fn click<J: JsEngine>(app: &mut App<J>, label: &str) {
	let commands = &app.engine.frame().commands;
	let point = commands
		.iter()
		.find_map(|command| match command {
			Command::Text(text) if text.text == label => Some(text.origin),
			_ => None,
		})
		.unwrap_or_else(|| panic!("描画命令に {label} がありません"));
	app.click(point.x + 3.0, point.y - 4.0);
}

/// 位置変更後にも一度の入力が一度だけ反映され、失敗した評価から戻れることを確かめる。
fn counter<J: JsEngine>(js: J) {
	let dir = tempfile::tempdir().unwrap();
	let root = dir.path();
	fs::create_dir(root.join("src")).unwrap();
	fs::write(root.join(ENTRY), APP).unwrap();
	fs::write(root.join(STYLE), CSS).unwrap();
	let mut compiler = Compiler::new(root, ENTRY);
	let mut app = App::from_js(js);
	app.engine
		.apply_update(compiler.build_all().unwrap().into_update(1));
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	assert_eq!(
		app.texts(),
		["Velix", "My first Velix app", "0", "−", "＋", "リセット"]
	);
	click(&mut app, "−");
	assert_eq!(app.texts()[2], "-1");
	click(&mut app, "リセット");
	click(&mut app, "＋");
	assert_eq!(app.texts()[2], "1");

	let phone = Viewport::new(390.0, 844.0, 3.0);
	app.engine.handle(Event::Viewport(phone));
	click(&mut app, "＋");
	assert_eq!(app.texts()[2], "2");
	fs::write(root.join(STYLE), CSS.replace("#2563eb", "#047857")).unwrap();
	let css = compiler.apply_changes(&[STYLE.into()]).unwrap();
	assert!(css.modules.is_empty());
	app.engine.apply_update(css.into_update(2));
	assert_eq!(app.texts()[2], "2");
	assert!(app.engine.frame().commands.iter().any(|c| {
		matches!(c, Command::Text(run) if run.text=="2" && run.style.color.to_rgba8()==[4,120,87,255])
	}));

	let edited = APP
		.replace("My first Velix app", "カウンター")
		.replace("count.value++", "count.value += 2");
	fs::write(root.join(ENTRY), &edited).unwrap();
	let change = compiler.apply_changes(&[ENTRY.into()]).unwrap();
	assert_eq!(change.modules.len(), 1);
	app.engine.apply_update(change.into_update(3));
	assert_eq!(app.texts()[1..=2], ["カウンター", "2"]);
	click(&mut app, "＋");
	assert_eq!(app.texts()[2], "4");

	let broken = edited.replace(
		"const count = state(0);",
		"throw new Error('例外の確認'); const count = state(0);",
	);
	fs::write(root.join(ENTRY), broken).unwrap();
	let bad = compiler.apply_changes(&[ENTRY.into()]).unwrap();
	app.engine.apply_update(bad.into_update(4));
	assert!(
		app.errors().iter().any(|s| s.contains("例外の確認")),
		"{:?}",
		app.errors()
	);
	assert_eq!(app.texts()[2], "4");
	fs::write(root.join(ENTRY), APP).unwrap();
	app.engine.apply_update(
		compiler
			.apply_changes(&[ENTRY.into()])
			.unwrap()
			.into_update(5),
	);
	assert_eq!(app.texts()[2], "4");
	click(&mut app, "＋");
	assert_eq!(app.texts()[2], "5");
	click(&mut app, "リセット");
	assert_eq!(app.texts()[2], "0");
}

/// Android などで使用する QuickJS-NG を検証する。
#[test]
fn counter_quickjs() {
	counter(QuickJsEngine::new().unwrap());
}

/// Apple OS が提供する JavaScriptCore を検証する。
#[cfg(target_vendor = "apple")]
#[test]
fn counter_javascriptcore() {
	counter(velix_js_jsc::JscEngine::new().unwrap());
}
