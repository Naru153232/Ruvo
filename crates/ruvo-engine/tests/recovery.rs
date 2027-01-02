//! JS が上限を超えて止まった後も前の画面を保ち、新しい環境で復旧することを確認する。

mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use common::{App, Record, TestPlatform, TestText, module};
use ruvo_engine::Engine;
use ruvo_js_quickjs::{Limits, QuickJsEngine};
use ruvo_platform::{Command, Event, JsEngine, Scene, Viewport};
use ruvo_protocol::Resources;

/// 文字を1つ見せ、100 ミリ秒後に終わらない処理を始めるアプリ。
const LOOPS: &str = r#"
	__ruvo.commit([
		["create", 1, "view"], ["create", 2, "text"], ["text", 3, "前"],
		["insert", 2, 3], ["insert", 1, 2], ["root", 1],
	]);
	globalThis.setTimeout(() => { for (;;) {} }, 100);
"#;

/// 試験を待たせないよう、短い時間で中断する JS を作る。
fn short() -> QuickJsEngine {
	QuickJsEngine::with_limits(Limits {
		timeout: Duration::from_millis(200),
		..Limits::development()
	})
	.unwrap()
}

/// 画面の文字を読む。
fn texts(scene: &Scene) -> Vec<&str> {
	let texts = scene.commands.iter().filter_map(|command| match command {
		Command::Text(run) => Some(run.text.as_str()),
		_ => None,
	});

	texts.collect()
}

/// 開発版は止まった画面を残し、同じ番号の要素を使う次の更新で入れ替える。
#[test]
fn an_update_replaces_the_stopped_screen() {
	let mut app = App::from_js(short());

	app.update(vec![module("src/App.tsx", LOOPS)], "");
	assert_eq!(app.texts(), ["前"]);
	// タイマー登録時の実時間を含め、期限を確実に過ぎる。
	app.advance(1000.0);
	assert_eq!(app.errors().len(), 1, "{:?}", app.errors());

	// 止まった後の操作では、同じエラーを繰り返さない。
	app.click(5.0, 5.0);
	app.advance(1000.0);
	assert_eq!(app.errors().len(), 1, "{:?}", app.errors());
	assert_eq!(app.texts(), ["前"]);

	// 構文の誤りの間は前の画面を保つ。
	app.update(vec![module("src/App.tsx", "let = = 1;")], "");
	assert_eq!(app.errors().len(), 2, "{:?}", app.errors());
	assert_eq!(app.texts(), ["前"]);

	let fixed = r#"
		if (!__ruvo.hostInfo || !__ruvo.viewport) throw Error("起動時の値がない");
		__ruvo.commit([
			["create", 1, "view"], ["create", 2, "text"], ["text", 3, "後"],
			["insert", 2, 3], ["insert", 1, 2], ["root", 1],
		]);
	"#;

	app.update(vec![module("src/App.tsx", fixed)], "");
	assert_eq!(app.errors().len(), 2, "{:?}", app.errors());
	assert_eq!(app.texts(), ["後"]);
}

/// 新しい環境の依頼は、前の環境で使った番号の続きから始まる。
#[test]
fn request_numbers_continue_after_recovery() {
	let mut app = App::from_js(short());
	let source = r#"
		__ruvo.commit([["device", 7, "copy", "x"], ["media", 4, "pause"]]);
		globalThis.setTimeout(() => { for (;;) {} }, 100);
	"#;

	app.update(vec![module("src/App.tsx", source)], "");
	app.advance(1000.0);
	let check = r#"console.log([__ruvo.deviceId, __ruvo.dialogId, __ruvo.mediaId].join());"#;

	app.update(vec![module("src/App.tsx", check)], "");
	assert!(
		app.record
			.borrow()
			.logs
			.iter()
			.any(|log| log.contains("7,0,4"))
	);
}

/// 配布版は一度だけ自動で起動し直し、すぐにまた止まったら繰り返さない。
#[test]
fn packaged_apps_restart_once() {
	let source = format!(
		"(() => {{\n{}\n{}\ninstallPackage(\"app\", [[\"app\", () => {{\n{}\n}}]]);\n}})();",
		include_str!("../src/bootstrap.js"),
		include_str!("../src/package.js"),
		LOOPS,
	);
	let record = Rc::new(RefCell::new(Record::default()));
	let mut js = short();

	js.eval("application.js", &source).unwrap();
	let mut engine = Engine::from_package(
		TestPlatform(record.clone(), None),
		js,
		TestText,
		Viewport::new(400.0, 300.0, 1.0),
		Resources::default(),
	)
	.unwrap();
	let loads = Rc::new(RefCell::new(0));
	let count = loads.clone();

	engine.set_restart_source(move || {
		*count.borrow_mut() += 1;
		Ok(source.clone())
	});

	for _ in 0..10 {
		record.borrow_mut().now += 1000.0;
		let now = record.borrow().now;

		if record.borrow().wake.is_some_and(|wake| wake <= now) {
			record.borrow_mut().wake = None;
			engine.handle(Event::Wake);
		}

		assert_eq!(texts(engine.frame()), ["前"]);
	}

	assert_eq!(*loads.borrow(), 1);
}
