//! 評価、呼び出し、Promise、エラーの位置、作成と破棄を確認する。

use ruvo_js_quickjs::QuickJsEngine;
use ruvo_platform::JsEngine;

/// 呼び出しの後に、Promiseの処理まで終わっていることを確認する。
#[test]
fn calls_run_pending_jobs() {
	let mut js = QuickJsEngine::new().unwrap();

	js.eval(
		"host.js",
		"let seen = ''; globalThis.__ruvoHost = {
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

/// 終わらない Promise、循環参照、失敗した処理を残したまま、作成と破棄を繰り返せる。
///
/// QuickJS は、値を残して実行環境を閉じると異常終了する。AddressSanitizer では解放後の使用も分かる。
#[test]
fn can_be_dropped_with_unfinished_work() {
	for round in 0..20 {
		let mut js = QuickJsEngine::new().unwrap();

		js.eval(
			"host.js",
			"const kept = []; globalThis.__ruvoHost = {
				start(text) {
					const cycle = { text }; cycle.self = cycle; kept.push(cycle);
					new Promise(() => {}).then(() => kept.push(text));
					Promise.resolve().then(() => { throw Error(text); });
					return `${kept.length}`;
				},
				fail(text) { throw Error(text); },
			};",
		)
		.unwrap();
		assert_eq!(js.call("start", "日本語").unwrap(), "1");
		assert!(js.call("fail", "失敗").is_err());

		if round % 2 == 0 {
			js.collect_garbage();
		}
	}
}

/// 片方を破棄しても、同じスレッドの別の実行環境は動き続け、値も混ざらない。
#[test]
fn environments_do_not_share_state() {
	let source = "let last = ''; globalThis.__ruvoHost = {
		set(text) { last = text; }, get() { return last; },
	};";
	let mut first = QuickJsEngine::new().unwrap();
	let mut second = QuickJsEngine::new().unwrap();

	first.eval("host.js", source).unwrap();
	second.eval("host.js", source).unwrap();
	// 値を返さない関数の結果は使わない。
	let _ = first.call("set", "一つ目");
	assert_eq!(second.call("get", "").unwrap(), "");
	let _ = second.call("set", "二つ目");
	drop(first);
	assert_eq!(second.call("get", "").unwrap(), "二つ目");
}
