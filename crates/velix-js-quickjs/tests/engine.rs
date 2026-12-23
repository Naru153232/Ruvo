//! 評価、呼び出し、Promise、エラーの位置を確認する。

use velix_js_quickjs::QuickJsEngine;
use velix_platform::JsEngine;

/// 呼び出しの後に、Promiseの処理まで終わっていることを確認する。
#[test]
fn calls_run_pending_jobs() {
	let mut js = QuickJsEngine::new().unwrap();

	js.eval(
		"host.js",
		"let seen = ''; globalThis.__velixHost = {
			start(text) { Promise.resolve().then(() => { seen = text; }); return seen; },
			read() { return seen; },
		};",
	)
	.unwrap();
	assert_eq!(js.call("start", "日本語").unwrap(), "");
	assert_eq!(js.call("read", "").unwrap(), "日本語");
	assert!(js.call("missing", "").is_err());
}

/// 構文エラーと実行時エラーの、ファイルと行がわかることを確認する。
#[test]
fn errors_carry_a_position() {
	let mut js = QuickJsEngine::new().unwrap();
	let error = js
		.eval("src/App.tsx", "let a = 1;\nlet = = 2;")
		.unwrap_err();

	assert_eq!(error.module.as_deref(), Some("src/App.tsx"));
	assert_eq!(error.line, Some(2), "{error:?}");
	assert!(error.message.starts_with("SyntaxError: "), "{error:?}");
	let error = js.eval("b.ts", "\n\nmissing();").unwrap_err();

	assert_eq!((error.line, error.column), (Some(3), Some(1)), "{error:?}");
}
