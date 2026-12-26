//! 値の保管の依頼と、中止、画面の更新、終了が重なったときの境界を検査する。
//!
//! 値はすべて架空の文字列で、OS の保管場所には触れない。失敗の表示に値を出さないよう、
//! 値を含みうるものは `assert!` で一致だけを確かめる。

mod common;

use std::rc::Rc;

use common::App;
use ruvo_compiler::Compiler;
use ruvo_js_quickjs::QuickJsEngine;
use ruvo_platform::{DeviceError, JsEngine, ServiceReply};

/// 保管場所にある想定の値。
const STORED: &str = "dummy-stored-value";
/// アプリが保存する値。
const SAVED: &str = "dummy-saved-value";

const SOURCE: &str = r#"
	import { Button, state } from "ruvo";
	import { SecureStorage } from "ruvo/device";
	const status = state("準備");
	let job;
	/** 押すたびに、読み取りの開始と中止を切り替える。値は画面に出さない。 */
	async function act() {
		if (job) return job.cancel();
		try {
			status.value = "待機";
			job = SecureStorage.get("session");
			const value = await job;
			status.value = value === null ? "なし" : `${value.length} 文字`;
			await SecureStorage.set("session", "dummy-saved-value");
			status.value = "保存済み";
		} catch (error) {
			status.value = error.code;
		} finally {
			job = undefined;
		}
	}
	/** ボタンを一つだけ描く。 */
	export default function App() {
		return <Button onPress={act}>{status.value}</Button>;
	}
"#;

/// `source` を読み込み、ボタンにフォーカスを移したアプリを返す。
fn start<J: JsEngine>(js: J, source: &str) -> App<J> {
	let mut app = App::from_js(js);

	update(&mut app, source, 1);
	assert!(app.key("Tab"));
	app
}

/// 変換した `source` に差し替える。
fn update<J: JsEngine>(app: &mut App<J>, source: &str, revision: u32) {
	let root = tempfile::tempdir().unwrap();

	std::fs::write(root.path().join("App.tsx"), source).unwrap();

	let output = Compiler::new(root.path(), "App.tsx").build_all().unwrap();

	app.engine.apply_update(output.into_update(revision.into()));
}

/// 記録とエラーに値がないことを確かめる。失敗しても値は表示しない。
fn assert_no_values<J: JsEngine>(app: &mut App<J>) {
	let logs = app.record.borrow().logs.join("\n");
	let shown = [logs, app.errors().join("\n"), app.texts().join("\n")].join("\n");

	for value in [STORED, SAVED] {
		assert!(!shown.contains(value), "記録か画面に値が出ています");
	}
}

/// 最後に始まった依頼の番号。
fn last<J: JsEngine>(app: &App<J>) -> u64 {
	*app.record.borrow().services.last().unwrap()
}

/// 読み取った値の応答。
fn stored() -> Result<ServiceReply, DeviceError> {
	Ok(ServiceReply::Secret(Some(STORED.to_owned())))
}

/// 完了、中止、中止後と二重の結果、失敗を順に試す。
fn check(js: impl JsEngine) {
	let mut app = start(js, SOURCE);

	assert!(app.key("Enter"));
	assert_eq!(app.texts(), ["待機"]);

	let first = last(&app);

	assert!(app.key("Enter"));
	assert_eq!(app.texts(), ["cancelled"]);
	assert_eq!(app.record.borrow().cancelled_services, [first]);

	// 中止した後に届いた値では、次の依頼も画面も動かない。
	assert!(app.key("Enter"));
	app.engine.complete_service(first, stored());
	assert_eq!(app.texts(), ["待機"]);

	let second = last(&app);

	app.engine.complete_service(second, stored());
	assert_eq!(app.texts(), ["18 文字"]);

	// 同じ番号の結果がもう一度届いても、次の保存は完了しない。
	app.engine.complete_service(second, stored());
	assert_eq!(app.texts(), ["18 文字"]);
	app.engine
		.complete_service(last(&app), Ok(ServiceReply::Done));
	assert_eq!(app.texts(), ["保存済み"]);

	assert!(app.key("Enter"));
	app.engine
		.complete_service(last(&app), Err(DeviceError::Denied));
	assert_eq!(app.texts(), ["denied"]);
	assert_eq!(app.record.borrow().services.len(), 4);
	assert_no_values(&mut app);
	assert!(app.errors().is_empty());
}

/// Android、Windows、Linux と同じ実行系で確かめる。
#[test]
fn quickjs() {
	check(QuickJsEngine::new().unwrap());
}

/// Apple の実行系でも同じ順で確かめる。
#[cfg(target_vendor = "apple")]
#[test]
fn javascriptcore() {
	check(ruvo_js_jsc::JscEngine::new().unwrap());
}

/// 待っている間に画面のコードを差し替えても、届いた値で古い処理が壊れない。
#[test]
fn a_reply_after_an_update_is_harmless() {
	let mut app = start(QuickJsEngine::new().unwrap(), SOURCE);

	assert!(app.key("Enter"));

	let token = last(&app);

	update(
		&mut app,
		r#"
			import { Text } from "ruvo";
			/** 保管を使わない画面。 */
			export default function App() { return <Text>差し替え後</Text>; }
		"#,
		2,
	);
	app.engine.complete_service(token, stored());
	assert_eq!(app.texts(), ["差し替え後"]);
	assert_no_values(&mut app);
	assert!(app.errors().is_empty());
}

/// 待っている依頼を残して終了できる。前のアプリへの結果は、次のアプリに届かない。
#[test]
fn a_reply_to_a_closed_app_does_not_reach_the_next_one() {
	let mut previous = None;

	for _ in 0..3 {
		let mut app = start(QuickJsEngine::new().unwrap(), SOURCE);

		assert!(app.key("Enter"));

		if let Some(token) = previous.replace(last(&app)) {
			app.engine.complete_service(token, stored());
		}

		assert_eq!(app.texts(), ["待機"]);

		let record = app.record.clone();

		drop(app);
		assert_eq!(Rc::strong_count(&record), 1, "ホストが解放されていません");
	}
}
