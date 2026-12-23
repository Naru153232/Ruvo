//! 開発中と同梱版で、import() の評価時刻、共有、失敗からの復旧を検査する。

mod common;

use common::{App, module};
use std::fs;
use velix_compiler::Compiler;
use velix_js_quickjs::QuickJsEngine;
use velix_platform::JsEngine;

const MAIN: &str = "src/App.tsx";
const PAGE: &str = "src/page.ts";

/// モジュールの中から複数回 import し、同じ評価結果への参照と更新後の値を読み取る。
fn exercise(mut js: impl JsEngine, packaged: bool) {
	let root = tempfile::tempdir().unwrap();

	fs::write(
		root.path().join("app.ts"),
		r#"
		export const title = "夕景";
		const first = import("./page");
		const second = import("./page.js");
		console.log("呼び出し後");
		Promise.all([first, second]).then(([a, b]) => {
			a.advance();
			console.log(a === b, b.default(), b.n);
		});
	"#,
	)
	.unwrap();
	fs::write(
		root.path().join("page.ts"),
		r#"
		import { title } from "./app";
		console.log("評価");
		export let n = 0;
		export function advance() { n++; }
		export default function current() { return title; }
	"#,
	)
	.unwrap();
	let files = Compiler::new(root.path(), "app.ts").build_all().unwrap();
	let expected = ["呼び出し後", "評価", "true 夕景 1"];

	if packaged {
		js.eval("application.js", &files.bundle().unwrap()).unwrap();
		assert_eq!(js.call("start", "").unwrap(), "true");
		let output: serde_json::Value =
			serde_json::from_str(&js.call("drain", "").unwrap()).unwrap();

		assert_eq!(output["errors"], serde_json::json!([]));
		let logs: Vec<_> = output["logs"]
			.as_array()
			.unwrap()
			.iter()
			.map(|pair| pair[1].as_str().unwrap())
			.collect();

		assert_eq!(logs, expected);
	} else {
		let mut app = App::from_js(js);

		app.engine.apply_update(files.into_update(1));
		assert!(app.errors().is_empty(), "{:?}", app.errors());
		assert_eq!(app.record.borrow().logs, expected);
	}
}

/// 更新前に開いていない画面は評価しない。開いた後は更新対象を依存元へ伝える。
fn replace(js: impl JsEngine) {
	let mut app = App::from_js(js);
	let entry = module(
		MAIN,
		r#"
		console.log("起動");
		setTimeout(() => __importAsync("src/page.ts").then(m => console.log(m.n)), 10);
	"#,
	);
	let page = |n| {
		module(
			PAGE,
			&format!("__export({{n:()=>{n}}}); console.log('評価');"),
		)
	};

	app.update(vec![entry, page(1)], "");
	app.update(vec![page(2)], "");
	assert_eq!(app.record.borrow().logs, ["起動"]);
	app.advance(40.0);
	assert_eq!(app.record.borrow().logs, ["起動", "評価", "2"]);
	app.record.borrow_mut().logs.clear();
	app.update(vec![page(3)], "");
	assert_eq!(app.record.borrow().logs, ["起動"]);
	app.advance(40.0);
	assert_eq!(app.record.borrow().logs, ["起動", "評価", "3"]);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}

/// 同じ失敗を共有し、途中で設定したタイマーを解除し、次の保存で成功する。
fn recover(js: impl JsEngine) {
	let mut app = App::from_js(js);
	let entry = module(
		MAIN,
		r#"
		const open = () => __importAsync("src/page.ts").then(m => m.title, e => e);
		Promise.all([open(), open()]).then(([a, b]) => console.log(a === b, a));
	"#,
	);
	let broken = module(
		PAGE,
		r#"
		console.log("開始");
		setInterval(() => console.log("漏れ"), 1);
		throw 0;
	"#,
	);

	app.update(vec![entry, broken], "");
	app.advance(50.0);
	assert_eq!(app.record.borrow().logs, ["開始", "true 0"]);
	app.update(vec![module(PAGE, "__export({title: () => '復旧'});")], "");
	app.advance(50.0);
	assert_eq!(app.record.borrow().logs, ["開始", "true 0", "true 復旧"]);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}

/// 古いイベントハンドラーが残っても、差し替え後のモジュールを実行させない。
#[test]
fn stale_callbacks_do_not_start_new_modules() {
	let mut app = App::new();

	app.update(
		vec![module(
			MAIN,
			r#"
		globalThis.old = () => __importAsync("src/page.ts").catch(() => console.log("中止"));
	"#,
		)],
		"",
	);
	app.update(
		vec![
			module(MAIN, "globalThis.old();"),
			module(PAGE, "console.log('無効');"),
		],
		"",
	);
	assert_eq!(app.record.borrow().logs, ["中止"]);
	assert!(app.errors().is_empty());
}

/// QuickJS のジョブキューで確認する。
#[test]
fn quickjs() {
	let engine = || QuickJsEngine::new().unwrap();

	exercise(engine(), false);
	exercise(engine(), true);
	replace(engine());
	recover(engine());
}

/// Apple のエンジンで同じ順序と復旧を確認する。
#[cfg(target_vendor = "apple")]
#[test]
fn javascriptcore() {
	let engine = || velix_js_jsc::JscEngine::new().unwrap();

	exercise(engine(), false);
	exercise(engine(), true);
	replace(engine());
	recover(engine());
}
