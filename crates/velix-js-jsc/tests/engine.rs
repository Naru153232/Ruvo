//! 実際の JavaScriptCore で、評価、呼び出し、例外の扱いを確認する。

#![cfg(any(target_vendor = "apple", feature = "gtk"))]

use velix_js_jsc::JscEngine;
use velix_platform::{JsEngine, ScriptError};

/// `source` を評価した実行環境を返す。
fn engine(source: &str) -> JscEngine {
	let mut engine = JscEngine::new().unwrap();

	engine.eval("host.js", source).unwrap();
	engine
}

/// 評価したときのエラーを返す。
fn error(source: &str) -> ScriptError {
	JscEngine::new()
		.unwrap()
		.eval("src/App.tsx", source)
		.unwrap_err()
}

/// 登録した関数に文字列を渡し、結果の文字列を受け取れる。
#[test]
fn calls_a_host_function() {
	let mut engine = engine("globalThis.__velixHost = { echo: (text) => `<${text}>` }");

	assert_eq!(engine.call("echo", "a").as_deref(), Ok("<a>"));
}

/// 日本語、絵文字、途中の NUL を壊さずに往復できる。
#[test]
fn keeps_every_character() {
	let mut engine = engine("globalThis.__velixHost = { echo: (text) => text + text.length }");

	assert_eq!(engine.call("echo", "日👨‍👩‍👧\0x").as_deref(), Ok("日👨‍👩‍👧\0x11"));
}

/// 値を返さない関数は空の文字列になる。
#[test]
fn treats_undefined_as_empty() {
	let mut engine = engine("globalThis.__velixHost = { nothing() {} }");

	assert_eq!(engine.call("nothing", "").as_deref(), Ok(""));
}

/// `this` は `__velixHost` になる。
#[test]
fn binds_this_to_the_host_object() {
	let mut engine =
		engine("globalThis.__velixHost = { name: 'velix', who() { return this.name } }");

	assert_eq!(engine.call("who", "").as_deref(), Ok("velix"));
}

/// 前に評価した内容は次の評価でも残る。
#[test]
fn keeps_globals_between_scripts() {
	let mut engine =
		engine("globalThis.count = 1; globalThis.__velixHost = { get: () => `${count}` }");

	engine.eval("next.js", "count += 1").unwrap();
	assert_eq!(engine.call("get", "").as_deref(), Ok("2"));
}

/// Promise の続きは、呼び出しが戻るまでに進む。
#[test]
fn drains_promises_before_returning() {
	let mut engine = engine(
		"let done = 'no'; globalThis.__velixHost = {
			start() { Promise.resolve().then(() => Promise.resolve()).then(() => { done = 'yes' }) },
			done: () => done,
		}",
	);

	engine.call("start", "").unwrap();
	assert_eq!(engine.call("done", "").as_deref(), Ok("yes"));
}

/// 例外の内容、ファイル、行、列を返す。
#[test]
fn reports_where_an_exception_was_thrown() {
	let error = error("const a = 1;\nthrow new TypeError('だめ');");

	assert_eq!(error.message, "TypeError: だめ");
	assert_eq!(error.module.as_deref(), Some("src/App.tsx"));
	assert_eq!(error.line, Some(2));
	assert!(error.column.is_some());
}

/// 構文エラーでも、ファイルと行を返す。
#[test]
fn reports_where_a_syntax_error_is() {
	let error = error("let a = 1;\nlet = = 2;");

	assert!(error.message.starts_with("SyntaxError"), "{error:?}");
	assert_eq!(error.module.as_deref(), Some("src/App.tsx"));
	assert_eq!(error.line, Some(2));
}

/// Error でない値や、文字列にできない値を投げても落ちない。
#[test]
fn survives_unusual_exceptions() {
	assert_eq!(error("throw 'text'").message, "text");
	assert_eq!(error("throw undefined").message, "undefined");
	let hostile = error("throw { toString() { throw 1 }, get line() { throw 2 } }");

	assert!(!hostile.message.is_empty());
	assert_eq!(hostile.line, None);
}

/// 例外の後も、同じ実行環境を使い続けられる。
#[test]
fn keeps_working_after_an_exception() {
	let mut engine = engine(
		"globalThis.__velixHost = { fail() { throw new Error('x') }, deep() { return this.deep() }, ok: () => 'ok' }",
	);

	assert_eq!(engine.call("fail", "").unwrap_err().message, "Error: x");
	assert!(
		engine
			.call("deep", "")
			.unwrap_err()
			.message
			.starts_with("RangeError")
	);
	assert_eq!(engine.call("ok", "").as_deref(), Ok("ok"));
}

/// 共通の JS が読み込まれていない場合や、関数がない場合はエラーになる。
#[test]
fn reports_missing_functions() {
	assert!(JscEngine::new().unwrap().call("echo", "").is_err());
	let error = engine("globalThis.__velixHost = {}")
		.call("echo", "")
		.unwrap_err();

	assert!(error.message.contains("echo"), "{error:?}");
}

/// 実行環境は互いに独立し、破棄と GC を繰り返しても使える。
#[test]
fn isolates_contexts() {
	for _ in 0..20 {
		let mut first =
			engine("globalThis.value = 'a'; globalThis.__velixHost = { get: () => value }");
		let mut second = JscEngine::new().unwrap();

		second
			.eval(
				"other.js",
				"globalThis.__velixHost = { get: () => typeof value }",
			)
			.unwrap();
		first.collect_garbage();
		assert_eq!(first.call("get", "").as_deref(), Ok("a"));
		assert_eq!(second.call("get", "").as_deref(), Ok("undefined"));
	}
}
