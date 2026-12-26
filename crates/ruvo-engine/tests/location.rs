//! 架空の座標と疑似時計だけで、二つの実行系と位置の取得の境界を検査する。

mod common;

use common::{App, module};
use ruvo_compiler::Compiler;
use ruvo_js_quickjs::QuickJsEngine;
use ruvo_platform::{DeviceError, Event, JsEngine, Lifecycle, LocationFix};

const SOURCE: &str = r#"
	import { Button, state } from "ruvo";
	import { Location } from "ruvo/device";
	const status = state("準備");
	let job;
	Location.permission().then((value) => { status.value = value; });
	/** クリックごとに開始と中止を切り替える。 */
	async function act() {
		if (job) return job.cancel();
		try {
			status.value = "待機";
			job = Location.current();
			const point = await job;
			status.value = [point.latitude, point.longitude, point.accuracy, point.timestamp].join("/");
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

/// 実際の測位元には接続しない。値は丸めた後にだけ JS に届く。
fn fixture() -> LocationFix {
	LocationFix::new(12.346, -45.676, 20.1, 1234567).unwrap()
}

/// 許可照会、キャンセル、遅れた値、背面への移行、時間切れと復旧を通して試す。
fn check(js: impl JsEngine) {
	let root = tempfile::tempdir().unwrap();

	std::fs::write(root.path().join("App.tsx"), SOURCE).unwrap();
	let update = Compiler::new(root.path(), "App.tsx").build_all().unwrap();
	let mut app = App::from_js(js);

	app.engine.apply_update(update.into_update(1));
	assert_eq!(app.texts(), ["prompt"]);
	assert!(app.record.borrow().locations.is_empty());
	assert!(app.key("Tab"));
	assert!(app.key("Enter"));
	assert_eq!(app.texts(), ["待機"]);
	assert!(app.key("Enter"));
	assert_eq!(app.texts(), ["cancelled"]);
	assert!(app.key("Enter"));
	app.engine.complete_location(1, Ok(fixture()));
	assert_eq!(app.texts(), ["待機"]);
	app.engine.complete_location(2, Err(DeviceError::Denied));
	assert_eq!(app.texts(), ["denied"]);
	assert!(app.key("Enter"));
	app.engine.handle(Event::Lifecycle(Lifecycle::Inactive));
	assert_eq!(app.texts(), ["待機"]);
	app.engine.handle(Event::Lifecycle(Lifecycle::Background));
	app.engine.complete_location(3, Ok(fixture()));
	app.engine.handle(Event::Lifecycle(Lifecycle::Active));
	assert_eq!(app.texts(), ["cancelled"]);
	assert!(app.key("Enter"));
	// JS の時計は Date.now() の経過も足すので、遅い実行（Sanitizer など）でも期限を過ぎる幅にする。
	app.advance(60_000.0);
	assert_eq!(app.texts(), ["timeout"]);
	assert!(app.key("Enter"));
	app.engine.complete_location(5, Ok(fixture()));
	app.engine.complete_location(5, Err(DeviceError::Denied));
	assert_eq!(app.texts(), ["12.35/-45.68/821/1234567"]);
	assert_eq!(app.record.borrow().locations, [1, 2, 3, 4, 5]);
	assert_eq!(app.record.borrow().cancelled_locations, [1, 3, 4]);
	assert!(app.record.borrow().logs.is_empty());
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}

/// Android と同じ実行系に変換済みのアプリを読み込む。
#[test]
fn quickjs() {
	check(QuickJsEngine::new().unwrap());
}

/// Apple の実行系でも同じ代役で契約を確認する。
#[cfg(target_vendor = "apple")]
#[test]
fn javascriptcore() {
	check(ruvo_js_jsc::JscEngine::new().unwrap());
}

/// SDK を使わない命令に対しても形式、押下、同時要求と背面移行を検査する。
#[test]
fn one_request_per_press() {
	let mut app = App::new();
	let code = r#"
		const { commit, onEvent } = globalThis.__ruvo;
		globalThis.__ruvo.deviceResult = m => console.log(m.error || m.value);
		commit([["create",1,"button"],["root",1],["location",1,"query"],
			["location",2,"current"],["location",3,"current","extra"],["location",4,"watch"]]);
		let next = 5;
		onEvent((id, type) => {
			if (type !== "click") return;
			commit([["location",next++,"current"],["camera",next++,"capture"],
				["location",next++,"current"],["location",1000,"cancel"]]);
		});
	"#;

	app.update(vec![module("src/App.tsx", code)], "");
	assert!(app.engine.accessibility_activate(1));
	assert!(app.engine.accessibility_activate(1));
	assert_eq!(app.record.borrow().locations, [1]);
	assert!(app.record.borrow().captures.is_empty());
	app.engine.handle(Event::Lifecycle(Lifecycle::Background));
	app.engine.complete_location(1, Ok(fixture()));
	assert_eq!(app.record.borrow().cancelled_locations, [1]);
	assert_eq!(
		app.record.borrow().logs,
		[
			"prompt",
			"denied",
			"invalid",
			"invalid",
			"denied",
			"denied",
			"busy",
			"denied",
			"denied",
			"cancelled",
		]
	);
	assert!(app.errors().is_empty());
}
