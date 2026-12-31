//! JS 処理系が違っても、ホストを呼ぶときの this、戻り値、例外を同じように扱う。

use ruvo_platform::JsEngine;

/// 文字列以外を文字列化した場合にも気付けるよう、変換時に例外を投げる値を用意する。
fn check_call(mut js: impl JsEngine) {
	js.eval(
		"host.js",
		r#""use strict";
		globalThis.__ruvoHost = {
			identity() { return this === globalThis.__ruvoHost ? "host" : "other"; },
			number() { return 10; },
			none() {},
			object() { return { toString() { throw new Error("unexpected conversion"); } }; },
			fail() { throw new Error("host failure"); },
			text(value) { return value; }
		};"#,
	)
	.unwrap();

	assert_eq!(js.call("identity", "").unwrap(), "host");
	for method in ["number", "none", "object"] {
		assert_eq!(js.call(method, "").unwrap(), "", "{method}");
	}

	let error = js.call("fail", "").unwrap_err();

	assert!(error.message.contains("host failure"));
	assert!(js.call("missing", "").is_err());
	assert_eq!(js.call("text", "あ\0b").unwrap(), "あ\0b");
}

/// QuickJS はデスクトップと Android でも同じ呼び出し規約を使う。
#[test]
fn quickjs_host_call() {
	check_call(ruvo_js_quickjs::QuickJsEngine::new().unwrap());
}

/// Apple では JavaScriptCore に対しても同じ試験を実行する。
#[cfg(target_vendor = "apple")]
#[test]
fn javascriptcore_host_call() {
	check_call(ruvo_js_jsc::JscEngine::new().unwrap());
}
