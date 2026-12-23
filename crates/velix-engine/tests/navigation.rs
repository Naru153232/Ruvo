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
	assert_eq!(app.engine.back_target(), None);
	activate(&mut app, "本を検索");
	app.engine.replace_text(None, "波");
	let book = element(&mut app, "波の手紙");

	assert!(!app.texts().iter().any(|text| text == "光の地図"));
	activate(&mut app, "波の手紙");
	let details = app.engine.back_target().expect("詳細画面");

	assert!(!app.engine.accessibility_activate(book));
	assert!(!app.engine.accessibility_escape(book));
	assert!(app.engine.text_input_state().is_none());
	activate(&mut app, "メモを書く");
	let editor = app.engine.back_target().expect("編集画面");

	assert_ne!(editor, details);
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
	assert_eq!(app.engine.back_target(), Some(details));
	assert!(app.key("GoBack"));
	assert_eq!(book, element(&mut app, "波の手紙"));
	assert_eq!(app.engine.back_target(), None);
	assert!(!app.key("GoBack"));
	activate(&mut app, "メモ");
	assert!(app.texts().iter().any(|text| text == "海辺の場面"));
	activate(&mut app, "本棚");
	assert_eq!(book, element(&mut app, "波の手紙"));
	assert!(!app.texts().iter().any(|text| text == "光の地図"));
	activate(&mut app, "波の手紙");
	activate(&mut app, "メモを修正");
	assert!(app.key("Escape"));
	let edit = element(&mut app, "メモを修正");

	activate(&mut app, "メモを修正");
	let title = element(&mut app, "メモの編集");

	assert!(!app.engine.accessibility_escape(edit));
	assert!(app.engine.accessibility_escape(title));
	app.advance(220.0);
	assert!(!app.engine.accessibility_escape(title));
	assert!(app.engine.accessibility_escape(edit));
	app.advance(220.0);
	assert!(!app.engine.accessibility_escape(book));
	assert_eq!(app.engine.back_target(), None);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	assert!(
		app.record.borrow().logs.is_empty(),
		"{:?}",
		app.record.borrow().logs
	);
}

/// JS から届く真偽値と親子関係を検査し、操作できない画面では端を専有しない。
#[test]
fn back_requires_a_visible_attached_screen() {
	let mut app = App::new();
	let source = r#"
		const { commit, onEvent } = globalThis.__velix;
		commit([["create",1,"view"],["create",2,"view"],["create",3,"view"],
			["root",1],["insert",1,2,null],["prop",2,"velixBack","true"]]);
		const steps = [
			[["prop",2,"velixBack",true]],
			[["prop",1,"style","display:none"]],
			[["prop",1,"style",null]],
			[["prop",1,"disabled",true]],
			[["prop",1,"disabled",false]],
			[["root",3]],
			[["root",1]],
			[["remove",2],["create",2,"view"],["insert",1,2,null]],
		];
		onEvent((_, kind) => {
			if (kind === "keydown") commit(steps.shift());
		});
	"#;

	app.update(vec![common::module("src/App.tsx", source)], "");
	assert_eq!(app.engine.back_target(), None);

	for expected in [true, false, true, false, true, false, true, false] {
		app.key("Next");
		app.engine.frame();
		assert_eq!(app.engine.back_target(), expected.then_some(2));
	}

	assert!(app.errors().is_empty(), "{:?}", app.errors());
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

/// テスト用の時計を進めながら、別スレッドのファイル操作と入力の反映を待つ。
fn wait_for(app: &mut App<QuickJsEngine>, label: &str) {
	let start = std::time::Instant::now();

	loop {
		app.advance(20.0);
		assert!(app.errors().is_empty(), "{:?}", app.errors());

		if app
			.engine
			.semantics()
			.iter()
			.any(|item| item.label == label)
		{
			return;
		}

		assert!(start.elapsed().as_secs() < 5, "{label} {:?}", app.texts());
		std::thread::sleep(std::time::Duration::from_millis(1));
	}
}

/// 専用のアプリと保存先を使い、起動をまたぐメモの復元を試す。
fn open_library(base: &std::path::Path) -> App<QuickJsEngine> {
	let files = velix_storage::FileStorage::new(base.to_owned(), "library");
	let mut app = App::with_storage(QuickJsEngine::new().unwrap(), files);

	app.engine
		.handle(Event::Viewport(Viewport::new(390.0, 844.0, 2.0)));
	let update = Compiler::new(base, "App.tsx").build_all().unwrap();

	app.engine.apply_update(update.into_update(1));
	activate(&mut app, "波の手紙");
	app
}

/// 競合で読み出しや保存ができない場合にも、元のメモと書きかけの入力を保つ。
#[test]
fn preserves_drafts_and_saved_notes() {
	let dir = tempfile::tempdir().unwrap();
	let base = dir.path();

	fs::write(base.join("App.tsx"), APP).unwrap();
	fs::write(base.join("App.css"), CSS).unwrap();
	let storage = base.join("VelixStorage/library");

	fs::create_dir_all(&storage).unwrap();
	let guard = fs::File::create(storage.join("store.lock")).unwrap();

	guard.lock().unwrap();
	let mut app = open_library(base);

	wait_for(&mut app, "もう一度読み込む");
	assert!(!app.texts().iter().any(|text| text == "メモを書く"));
	guard.unlock().unwrap();
	activate(&mut app, "もう一度読み込む");
	wait_for(&mut app, "メモを書く");
	activate(&mut app, "メモを書く");
	activate(&mut app, "読書メモ");
	app.engine.replace_text(None, "潮風の記憶");
	guard.lock().unwrap();
	activate(&mut app, "保存する");
	wait_for(&mut app, "処理が混み合っています");
	activate(&mut app, "読書メモ");
	assert_eq!(app.engine.text_input_state().unwrap().text, "潮風の記憶");
	guard.unlock().unwrap();
	activate(&mut app, "保存する");
	wait_for(&mut app, "メモを修正");
	drop(app);

	let mut app = open_library(base);

	wait_for(&mut app, "潮風の記憶");
	activate(&mut app, "メモを修正");
	activate(&mut app, "メモを削除");
	activate(&mut app, "編集に戻る");
	activate(&mut app, "キャンセル");
	element(&mut app, "潮風の記憶");
	activate(&mut app, "メモを修正");
	activate(&mut app, "メモを削除");
	activate(&mut app, "削除する");
	wait_for(&mut app, "メモはまだありません。");
	drop(app);
	wait_for(&mut open_library(base), "メモを書く");
}
