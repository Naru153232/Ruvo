//! 実際の読書ノートでルーター、入力、履歴、支援技術、保存後の更新を組み合わせる。

mod common;

use common::App;
use std::fs;
use velix_compiler::Compiler;
use velix_js_quickjs::QuickJsEngine;
use velix_platform::{Event, JsEngine, NodeId, Viewport};

const APP: &str = include_str!("../../../examples/navigation/src/App.tsx");
const CSS: &str = include_str!("../../../examples/navigation/src/App.css");

/// 表示中のラベルを一意に特定し、背面の画面が読み上げの一覧に残らないことを調べる。
fn element<J: JsEngine>(app: &mut App<J>, label: &str) -> NodeId {
	app.engine.frame();
	let nodes = app.engine.semantics();
	let matches: Vec<_> = nodes.iter().filter(|node| node.label == label).collect();
	assert_eq!(matches.len(), 1, "{label}: {nodes:?}");
	matches[0].id
}

/// 支援技術を経由してボタンを押すか、入力欄にフォーカスを置く。
fn activate<J: JsEngine>(app: &mut App<J>, label: &str) {
	let id = element(app, label);
	assert!(app.engine.accessibility_activate(id), "{label}");
	app.advance(220.0);
}

/// 検索した画面に戻り、書きかけのメモを保存してから別のタブに移る。
fn check_navigation<J: JsEngine>(js: J) {
	let folder = tempfile::tempdir().unwrap();
	let file = folder.path().join("App.tsx");
	fs::write(&file, APP).unwrap();
	fs::write(folder.path().join("App.css"), CSS).unwrap();
	let mut compiler = Compiler::new(folder.path(), "App.tsx");
	let mut app = App::from_js(js);
	let viewport = Viewport::new(390.0, 844.0, 2.0);
	app.engine.handle(Event::Viewport(viewport));
	let update = compiler.build_all().unwrap();
	assert!(
		update
			.modules
			.iter()
			.any(|module| module.id == "velix/router")
	);
	app.engine.apply_update(update.into_update(1));
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	assert!(!app.key("GoBack"));
	activate(&mut app, "本を検索");
	app.engine.replace_text(None, "波");
	let book = element(&mut app, "波の手紙");
	assert!(!app.texts().iter().any(|text| text == "光の地図"));
	activate(&mut app, "波の手紙");
	assert!(!app.engine.accessibility_activate(book));
	assert!(app.engine.text_input_state().is_none());
	activate(&mut app, "メモを書く");
	let save = element(&mut app, "保存する");
	assert!(!app.engine.accessibility_activate(save));
	activate(&mut app, "読書メモ");
	app.engine.replace_text(None, "海辺の場面");
	assert!(!app.texts().iter().any(|text| text == "一覧に戻る"));

	// TSX だけを再評価しても、前の画面と現在の編集中の文字を捨てない。
	fs::write(&file, APP.replace("メモを編集", "メモの編集")).unwrap();
	let changed = compiler.apply_changes(&[file]).unwrap();
	assert_eq!(changed.modules.len(), 1);
	app.engine.apply_update(changed.into_update(2));
	assert!(app.texts().iter().any(|text| text == "メモの編集"));
	let current = app.engine.text_input_state().unwrap();
	assert_eq!(current.text, "海辺の場面");
	activate(&mut app, "保存する");
	assert!(app.texts().iter().any(|text| text == "海辺の場面"));
	assert!(app.key("GoBack"));
	assert_eq!(book, element(&mut app, "波の手紙"));
	assert!(!app.key("GoBack"));
	activate(&mut app, "メモ");
	assert!(app.texts().iter().any(|text| text == "海辺の場面"));
	activate(&mut app, "本棚");
	assert_eq!(book, element(&mut app, "波の手紙"));
	assert!(!app.texts().iter().any(|text| text == "光の地図"));
	activate(&mut app, "波の手紙");
	activate(&mut app, "メモを修正");
	assert!(app.key("Escape"));
	element(&mut app, "メモを修正");
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	assert!(
		app.record.borrow().logs.is_empty(),
		"{:?}",
		app.record.borrow().logs
	);
}

/// QuickJS で履歴と入力を確かめる。
#[test]
fn navigation_quickjs() {
	check_navigation(QuickJsEngine::new().unwrap());
}

/// Apple の JavaScriptCore で同じ移動と入力を確かめる。
#[cfg(target_vendor = "apple")]
#[test]
fn navigation_javascriptcore() {
	check_navigation(velix_js_jsc::JscEngine::new().unwrap());
}
