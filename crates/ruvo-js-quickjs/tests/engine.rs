//! 評価、呼び出し、Promise、エラーの位置、作成と破棄を確認する。

use std::time::Duration;

use ruvo_js_quickjs::{Limits, QuickJsEngine};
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

/// 終わらない処理は同期でも Promise でも中断し、次の評価は空の環境で始まる。
#[test]
fn timeouts_discard_the_environment() {
	let limits = Limits {
		timeout: Duration::from_millis(50),
		..Limits::development()
	};
	let mut js = QuickJsEngine::with_limits(limits).unwrap();

	for source in [
		"globalThis.kept = 1; try { for (;;) {} } catch {} finally { for (;;) {} }",
		"globalThis.kept = 1; const again = () => Promise.resolve().then(again); again();",
	] {
		assert!(js.eval("loop.js", source).is_err());
		assert!(js.needs_restart());
		assert!(js.call("start", "").is_err());
		js.eval("check.js", "if ('kept' in globalThis) throw Error('kept');")
			.unwrap();
		assert!(!js.needs_restart());
	}
}

/// メモリの上限に達しても異常終了せず、作り直した環境では同じ上限で動き続ける。
#[test]
fn memory_limit_is_recoverable() {
	let limits = Limits {
		memory_bytes: 8 * 1024 * 1024,
		..Limits::development()
	};
	let mut js = QuickJsEngine::with_limits(limits).unwrap();

	for _ in 0..2 {
		let source = "globalThis.kept = []; for (;;) kept.push(new Array(1000).fill(1.5));";

		assert!(js.eval("grow.js", source).is_err());
		assert!(js.needs_restart());
		js.eval("check.js", "{ const list = [1, 2, 3]; list.map(String); }")
			.unwrap();
	}
}

/// 端末の情報が得られないときは既定値を保ち、小さい端末でも起動に要る量を残す。
#[test]
fn limits_follow_the_device() {
	let base = Limits::packaged().memory_bytes;
	let mib = 1024 * 1024;

	assert_eq!(Limits::packaged().with_memory_class(0).memory_bytes, base);
	assert_eq!(
		Limits::packaged().with_memory_class(48).memory_bytes,
		128 * mib
	);
	assert_eq!(
		Limits::packaged().with_memory_class(256).memory_bytes,
		256 * mib
	);
	assert_eq!(
		Limits::packaged().with_physical_memory(None).memory_bytes,
		base
	);
}
