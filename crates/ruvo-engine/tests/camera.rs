//! 合成した一枚の画素で、撮影の受付、完了、中止と画像の寿命を検査する。

mod common;

use common::{App, module};
use ruvo_compiler::Compiler;
use ruvo_js_quickjs::QuickJsEngine;
use ruvo_platform::{CameraFrame, DeviceError, JsEngine};

/// 端末のカメラを一度も開かず、同じ 2 ピクセルを OS の結果にする。
fn preview() -> CameraFrame {
	CameraFrame::new(2, 1, vec![10, 0, 0, 255, 0, 20, 0, 255]).unwrap()
}

/// 通常の TSX から撮影し、受け取った名前を Image に渡す。
fn camera(js: impl JsEngine) {
	let dir = tempfile::tempdir().unwrap();
	let source = r#"
		import { Button, Image, View, state } from "ruvo";
		import { Camera } from "ruvo/device";
		const status = state("撮影");
		const name = state("");
		let job;
		let photo;
		/** 最初の一枚を中止してから再度撮り、最後は同じ名前を解放後に使ってみる。 */
		async function act() {
			if (job) return job.cancel();
			if (photo) {
				photo.release();
				photo.release();
				name.value = name.value ? "" : photo.src;
				return;
			}
			try {
				job = Camera.capture();
				photo = await job;
				name.value = photo.src;
				status.value = photo.width + " × " + photo.height;
			} catch (error) {
				status.value = error.code;
			} finally {
				job = undefined;
			}
		}
		/** 起動時は照会だけで撮影しない。 */
		export default function App() {
			if (!Camera.isAvailable()) return null;
			return <View><Button onPress={act}>{status.value}</Button>
				{name.value ? <Image src={name.value} alt="合成画像"
					onLoadStart={() => { status.value = "開始"; }}
					onError={() => { status.value += "・失敗"; }}
					onLoadEnd={() => { status.value += "・終了"; }} /> : null}</View>;
		}
	"#;

	std::fs::write(dir.path().join("App.tsx"), source).unwrap();
	let update = Compiler::new(dir.path(), "App.tsx").build_all().unwrap();
	let mut app = App::from_js(js);

	app.engine.apply_update(update.into_update(1));
	assert_eq!(app.texts(), ["撮影"]);
	assert!(app.record.borrow().captures.is_empty());
	assert!(app.key("Tab"));
	assert!(app.key("Enter"));
	let first = app.record.borrow().captures[0];

	assert!(app.key("Enter"));
	assert_eq!(app.texts(), ["cancelled"]);
	assert_eq!(app.record.borrow().cancelled_captures, [first]);
	assert!(app.key("Enter"));
	let second = app.record.borrow().captures[1];

	app.engine.complete_capture(first, Ok(preview()));
	assert!(app.record.borrow().images.is_empty());
	app.engine
		.complete_capture(second, Err(DeviceError::Denied));
	assert_eq!(app.texts(), ["denied"]);
	assert!(app.key("Enter"));
	let third = app.record.borrow().captures[2];

	app.engine.complete_capture(third, Ok(preview()));
	app.engine
		.complete_capture(third, Err(DeviceError::Cancelled));
	assert_eq!(app.texts(), ["2 × 1"]);
	let (id, pixels) = app.record.borrow().images[0].clone();

	assert_eq!(pixels, preview().pixels());
	assert!(app.key("Enter"));
	app.engine.frame();
	assert!(app.record.borrow().released_images.contains(&id));
	assert!(app.key("Enter"));
	app.engine.frame();
	assert_eq!(app.record.borrow().images.len(), 1);
	app.engine.frame();
	assert_eq!(app.texts(), ["開始・失敗・終了"]);
	assert!(app.record.borrow().logs.is_empty());
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}

/// Android と同じ処理系で試す。
#[test]
fn quickjs() {
	camera(QuickJsEngine::new().unwrap());
}

/// Apple の処理系でも同じ代役で試す。
#[cfg(target_vendor = "apple")]
#[test]
fn javascriptcore() {
	camera(ruvo_js_jsc::JscEngine::new().unwrap());
}

/// SDK を経由しない命令も、引数、押下、二重実行と OS の画面の競合を調べる。
#[test]
fn enforces_click_and_arguments() {
	let mut app = App::new();
	let code = r#"
		const { commit, onEvent } = globalThis.__ruvo;
		globalThis.__ruvo.deviceResult = m => console.log(m.error);
		commit([["create",1,"button"],["root",1],
			["camera",1,"capture"],["camera",2,"capture","extra"],["camera",3,"other"]]);
		let next = 4;
		onEvent((id, type) => {
			if (type !== "click") return;
			commit([["camera",next++,"capture"],["camera",next++,"capture"],
				["notification",next++,"request"]]);
		});
	"#;

	app.update(vec![module("src/App.tsx", code)], "");
	assert!(app.engine.accessibility_activate(1));
	assert!(app.engine.accessibility_activate(1));
	assert_eq!(app.record.borrow().captures, [1]);
	assert!(app.record.borrow().notifications.is_empty());
	app.engine.complete_capture(1, Err(DeviceError::Cancelled));
	assert_eq!(
		app.record.borrow().logs,
		[
			"denied",
			"invalid",
			"invalid",
			"denied",
			"denied",
			"busy",
			"denied",
			"denied",
			"cancelled"
		]
	);
	assert!(app.errors().is_empty());
}
