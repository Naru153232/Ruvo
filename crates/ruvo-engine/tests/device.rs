//! コピーと触覚を実際の SDK から要求し、OS の代役だけに届くことを確認する。

mod common;

use common::{App, module};
use ruvo_compiler::Compiler;
use ruvo_js_quickjs::QuickJsEngine;
use ruvo_platform::{Impact, JsEngine};

/// 画面の起動と押下を区別し、Promise の完了、中止と OS の拒否を検査する。
fn actions(js: impl JsEngine) {
	let dir = tempfile::tempdir().unwrap();
	let source = r#"
		import { Button, state } from "ruvo";
		import { Clipboard, Haptics, DeviceError } from "ruvo/device";
		const status = state("開始");
		Clipboard.writeText("起動").catch((error) => { status.value = error.code; });

		/** 同じ押下ではコピーも触覚もそれぞれ一回だけ許可される。 */
		async function copy() {
			const cancelled = Clipboard.writeText("中止");
			cancelled.cancel();
			const active = Clipboard.writeText("海岸と桜🌸");
			const feedback = Haptics.impact("medium");
			const again = Haptics.impact("heavy");
			try {
				await cancelled;
			} catch (error) {
				if (!(error instanceof DeviceError) || error.code !== "cancelled") throw error;
			}
			const repeated = await again.catch((error) => error.code);
			const result = await active.then(() => "保存", (error) => error.code);
			await feedback;
			status.value = result + " " + repeated;
		}

		/** テスト中は両方の機能が使える。 */
		export default function App() {
			if (!Clipboard.isAvailable() || !Haptics.isAvailable()) return null;
			return <Button onPress={copy}>{status.value}</Button>;
		}
	"#;

	std::fs::write(dir.path().join("App.tsx"), source).unwrap();
	let update = Compiler::new(dir.path(), "App.tsx").build_all().unwrap();
	let mut app = App::from_js(js);

	app.engine.apply_update(update.into_update(1));
	assert_eq!(app.texts(), ["denied"]);
	assert_eq!(app.record.borrow().copies, 0);
	assert!(app.key("Tab"));
	assert!(app.key("Enter"));
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	assert_eq!(app.texts(), ["保存 denied"]);
	assert_eq!(app.record.borrow().clipboard, "海岸と桜🌸");
	assert_eq!(app.record.borrow().copies, 1);
	assert_eq!(app.record.borrow().impacts, [Impact::Medium]);
	app.record.borrow_mut().deny_copy = true;
	assert!(app.key("Enter"));
	assert_eq!(app.texts(), ["denied denied"]);
	assert_eq!(app.record.borrow().copies, 1);
	assert_eq!(app.record.borrow().impacts, [Impact::Medium; 2]);
	assert!(app.record.borrow().logs.is_empty());
	assert!(app.errors().is_empty());
}

/// QuickJS で確認する。
#[test]
fn actions_quickjs() {
	actions(QuickJsEngine::new().unwrap());
}

/// Apple の JS エンジンでも同じ操作を確認する。
#[cfg(target_vendor = "apple")]
#[test]
fn actions_javascriptcore() {
	actions(ruvo_js_jsc::JscEngine::new().unwrap());
}

/// SDK の検査を通さずに命令を送っても、Rust 側が呼び出しの時点と回数を制限する。
#[test]
fn enforces_user_gesture_at_engine_boundary() {
	let mut app = App::new();
	let raw = r#"
		const { commit, onEvent } = globalThis.__ruvo;
		commit([["create",1,"button"],["text",2,"実行"],["insert",1,2,null],["root",1],
			["device",1,"copy","起動時"],["device",2,"impact","heavy"]]);
		onEvent((id, type) => {
			if (type !== "click") return;
			commit([
				["device",3,"copy",false],["device",4,"impact","invalid"],
				["device",5,"copy","x".repeat(65537)],["device",6,"copy","最初"],
				["device",7,"copy","二度目"],["device",8,"impact","light"],
				["device",9,"impact","heavy"],
			]);
			setTimeout(() => commit([["device",10,"copy","タイマー"]]), 5);
		});
	"#;

	app.update(vec![module("src/App.tsx", raw)], "");
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	assert_eq!(app.record.borrow().copies, 0);
	assert!(app.record.borrow().impacts.is_empty());
	assert!(app.engine.accessibility_activate(1));
	app.advance(50.0);
	assert_eq!(app.record.borrow().copies, 1);
	assert_eq!(app.record.borrow().clipboard, "最初");
	assert_eq!(app.record.borrow().impacts, [Impact::Light]);
	assert!(app.errors().is_empty());
}

/// 写真の保存は 8 MiB の中身まで受け付け、ほかの手続きの上限は変えないことを確認する。
#[test]
fn photos_accept_larger_arguments() {
	for (method, bytes, starts) in [
		("save", 8 * 1024 * 1024, 1),
		("save", 9 * 1024 * 1024, 0),
		("status", 64 * 1024, 0),
	] {
		let size = usize::div_ceil(bytes, 3) * 4;
		let ops = format!(
			r#"["service", 1, "native", "photos", "{method}", JSON.stringify({{ data: "A".repeat({size}) }})]"#
		);
		let app = App::with_ops(&ops, "");

		assert_eq!(
			app.record.borrow().services.len(),
			starts,
			"{method} {bytes}"
		);
	}
}
