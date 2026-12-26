//! 仕様書のカウンターを実際の SDK、コンパイラと JS エンジンで動かして描画命令を確認する。

mod common;

use common::App;
use ruvo_compiler::Compiler;
use ruvo_js_quickjs::QuickJsEngine;
use ruvo_platform::{Command, Event, JsEngine, Viewport};
use std::fs;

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
		["Ruvo", "My first Ruvo app", "0", "−", "＋", "リセット"]
	);
	// 支援技術でも同じ要素を一度だけ操作でき、表示専用の文字は押せない。
	let nodes = app.engine.semantics();

	assert_eq!(nodes.len(), 6);
	assert!(!app.engine.accessibility_activate(nodes[0].id));
	assert!(!app.engine.accessibility_activate(u64::MAX));
	assert!(app.engine.accessibility_activate(nodes[4].id));
	assert_eq!(app.texts()[2], "1");
	assert!(app.engine.accessibility_activate(nodes[5].id));
	assert_eq!(app.texts()[2], "0");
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
		.replace("My first Ruvo app", "カウンター")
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
	counter(ruvo_js_jsc::JscEngine::new().unwrap());
}

/// アプリから独立したテストプロセスの常駐メモリを KiB で記録する。
#[cfg(unix)]
fn resident_kib() -> Option<u64> {
	let result = std::process::Command::new("ps")
		.args(["-o", "rss=", "-p", &std::process::id().to_string()])
		.output()
		.ok()?;

	String::from_utf8(result.stdout).ok()?.trim().parse().ok()
}

/// 反復更新でボタンのハンドラーが重複せず、状態が失われず、命令数も増えないことを検証する。
#[cfg(unix)]
fn repeated<J: JsEngine>(js: J, name: &str) {
	let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/counter");
	let mut compiler = Compiler::new(root, ENTRY);
	let mut app = App::from_js(js);
	let full = compiler.build_all().unwrap();

	app.engine.apply_update(full.clone().into_update(1));
	let commands = app.engine.frame().commands.len();
	let original = full
		.modules
		.into_iter()
		.find(|module| module.id == ENTRY)
		.unwrap();
	let count = std::env::var("RUVO_RELOADS")
		.ok()
		.and_then(|v| v.parse::<u64>().ok())
		.unwrap_or(1000);

	assert!((1..=100_000).contains(&count));

	for i in 0..=count {
		if i > 0 {
			let mut update = ruvo_compiler::UpdateSet {
				entry: ENTRY.into(),
				..Default::default()
			};
			// 同じ二つのコードを交互に使い回さず、毎回異なるモジュールを評価する。
			let label = format!("カウンター {i}");
			let mut module = original.clone();

			module.code = original.code.replace("My first Ruvo app", &label);
			update.modules.push(module);
			app.engine.apply_update(update.into_update(i + 1));
			click(&mut app, "＋");
			app.advance(180.0);
			let text = app.texts();

			assert_eq!(text[1], label);
			assert_eq!(text[2], i.to_string());
			assert_eq!(app.engine.frame().commands.len(), commands);
			assert!(app.errors().is_empty(), "{:?}", app.errors());
			app.record.borrow_mut().sent.clear();
		}

		if i % 100 == 0 || i == count {
			println!(
				"engine={name} updates={i} rss_kib={:?}",
				resident_kib().unwrap_or_default()
			);
		}
	}
}

/// 独立したプロセスで明示的にメモリを測る。
#[cfg(unix)]
#[test]
#[ignore = "単独プロセスで反復計測する"]
fn repeated_quickjs() {
	repeated(QuickJsEngine::new().unwrap(), "QuickJS");
}

/// Apple OS の実装も同一条件で 1,000 回測る。
#[cfg(target_vendor = "apple")]
#[test]
#[ignore = "単独プロセスで反復計測する"]
fn repeated_javascriptcore() {
	repeated(ruvo_js_jsc::JscEngine::new().unwrap(), "JavaScriptCore");
}

/// 固定したモジュールだけで同じアプリを起動し、開発用の更新機能が公開されていないことを確認する。
fn packaged<J: JsEngine>(mut js: J) {
	use common::{Record, TestPlatform, TestText};
	use std::{cell::RefCell, rc::Rc};
	let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/counter");
	let files = Compiler::new(root, ENTRY).build_all().unwrap();
	let source = files.bundle().unwrap();

	assert!(!source.contains("collectStale"));
	js.eval("application.js", &source).unwrap();
	js.eval(
		"check.js",
		"if ('apply' in __ruvoHost || 'define' in __ruvoHost) throw Error('dev');",
	)
	.unwrap();
	let mut engine = ruvo_engine::Engine::from_package(
		TestPlatform(Rc::new(RefCell::new(Record::default())), None),
		js,
		TestText,
		Viewport::new(390.0, 844.0, 2.0),
		ruvo_protocol::Resources {
			styles: files.styles,
			assets: files.assets,
		},
	)
	.unwrap();
	let texts = engine
		.frame()
		.commands
		.iter()
		.filter_map(|c| match c {
			Command::Text(run) => Some(run.text.as_str()),
			_ => None,
		})
		.collect::<Vec<_>>();

	assert_eq!(
		texts,
		["Ruvo", "My first Ruvo app", "0", "−", "＋", "リセット"]
	);
}

/// 同梱 JS を QuickJS で起動する。
#[test]
fn packaged_quickjs() {
	packaged(QuickJsEngine::new().unwrap());
}

/// 同梱 JS を JavaScriptCore で起動する。
#[cfg(target_vendor = "apple")]
#[test]
fn packaged_javascriptcore() {
	packaged(ruvo_js_jsc::JscEngine::new().unwrap());
}

/// 状態保持を無効にすると、未変更ファイルの state とコンポーネント内の state も初期化する。
#[test]
fn reset_on_script_change_only() {
	let dir = tempfile::tempdir().unwrap();
	let root = dir.path();

	fs::create_dir(root.join("src")).unwrap();
	let src = r#"
		import { Button, state } from "ruvo";
		import { outer } from "./count";
		import "./App.css";
		export default function App() {
			const local = state(1);
			return <Button onPress={() => { outer.value++; local.value++ }}>
				{`a${outer.value}-${local.value}`}
			</Button>;
		}
	"#;

	fs::write(root.join(ENTRY), src).unwrap();
	fs::write(root.join(STYLE), "").unwrap();
	fs::write(
		root.join("src/count.ts"),
		r#"import { state } from "ruvo"; export const outer = state(2);"#,
	)
	.unwrap();
	let mut compiler = Compiler::new(root, ENTRY);
	let mut app = App::from_js(QuickJsEngine::new().unwrap());

	app.engine
		.apply_update(compiler.build_all().unwrap().into_update(1));
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	click(&mut app, "a2-1");
	assert_eq!(app.texts(), ["a3-2"]);
	fs::write(root.join(STYLE), "button { color: red; }").unwrap();
	app.engine.apply_update(
		compiler
			.apply_changes(&[STYLE.into()])
			.unwrap()
			.into_update(2),
	);
	assert_eq!(app.texts(), ["a3-2"]);
	fs::write(root.join(ENTRY), src.replace("`a", "`b")).unwrap();
	let mut update = compiler
		.apply_changes(&[ENTRY.into()])
		.unwrap()
		.into_update(3);

	assert_eq!(update.modules.len(), 1);
	update.reset_state = true;
	app.engine.apply_update(update);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	assert_eq!(app.texts(), ["b2-1"]);
	click(&mut app, "b2-1");
	assert_eq!(app.texts(), ["b3-2"]);
}

/// 配布版でも、共通の JS の文は ID ではなく端末の言語で出る。
#[test]
fn packaged_messages_are_translated() {
	use common::{Record, TestPlatform, TestText};
	use std::{cell::RefCell, rc::Rc};

	let dir = tempfile::tempdir().unwrap();
	fs::write(
		dir.path().join("main.ts"),
		"console.log(\"a\".repeat(9000));\n",
	)
	.unwrap();
	let files = Compiler::new(dir.path(), "main.ts").build_all().unwrap();
	let mut js = QuickJsEngine::new().unwrap();

	js.eval("application.js", &files.bundle().unwrap()).unwrap();
	let record = Rc::new(RefCell::new(Record::default()));
	ruvo_platform::message::set_language("ja");
	ruvo_engine::Engine::from_package(
		TestPlatform(record.clone(), None),
		js,
		TestText,
		Viewport::new(390.0, 844.0, 2.0),
		ruvo_protocol::Resources {
			styles: files.styles,
			assets: files.assets,
		},
	)
	.unwrap();

	let logs = format!("{:?}", record.borrow().logs);

	assert!(logs.contains("aaaa"), "{logs}");
	assert!(logs.contains("文字を省略"), "{logs}");
}
