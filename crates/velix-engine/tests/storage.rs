//! 実際の SDK、JS エンジン、ホストで設定を保存し、別の Engine から読み直す。

mod common;

use std::fs;
use std::time::{Duration, Instant};

use common::App;
use velix_compiler::{Compiler, UpdateSet};
use velix_js_quickjs::QuickJsEngine;
use velix_platform::{ColorScheme, Event, JsEngine, Lifecycle, Viewport};
use velix_storage::FileStorage;

/// アプリ側の Promise が順に完了し、最後はホストが待機をやめることを観察する。
fn program() -> UpdateSet {
	let root = tempfile::tempdir().unwrap();
	let app = r#"
		import { Button, state, useViewport } from "velix";
		import { Storage, DeviceError } from "velix/storage";
		import { Keyboard, SystemTheme } from "velix/device";

		/** 現在の状態。既存の値を表示してから次の値を書き込む。 */
		export default function App() {
			const label = state("開始");
			useViewport();
			/** 保存先を一度読み、未登録なら書き込みと再読込を行う。 */
			async function save() {
				try {
					const old = await Storage.get("設定");
					if (old !== null) {
						await Storage.remove("設定");
						label.value = "再読込 " + old;
						return;
					}
					await Storage.set("設定", "夜の本棚 🌙");
					const job = Storage.set("設定", "中断");
					job.cancel();
					try {
						await job;
					} catch (e) {
						if (!(e instanceof DeviceError) || e.code !== "cancelled") throw e;
					}
					label.value = "保存 " + await Storage.get("設定");
				} catch (error) {
					label.value = error.code || "例外";
				}
			}
			return <Button onPress={save}>{label.value + " " + SystemTheme.current + " " + Keyboard.height}</Button>;
		}
	"#;

	fs::write(root.path().join("App.tsx"), app).unwrap();
	Compiler::new(root.path(), "App.tsx").build_all().unwrap()
}

/// 実時間を使う作業スレッドとテスト用の時計を進め、結果を検査する。
fn press<J: JsEngine>(app: &mut App<J>, expected: &str) {
	assert!(app.key("Tab"));
	assert!(app.key("Enter"));
	let start = Instant::now();

	loop {
		app.advance(5.0);
		assert!(app.errors().is_empty(), "{:?}", app.errors());
		let text = app.texts().join("");

		if !text.starts_with("開始") {
			assert_eq!(text, expected);
			break;
		}

		assert!(start.elapsed() < Duration::from_secs(5), "{text:?}");
		std::thread::sleep(Duration::from_millis(1));
	}

	assert!(app.record.borrow().wake.is_none());
	assert!(app.record.borrow().logs.is_empty());
}

/// 保存、再起動後の読み込み、削除、非対応のホストを確かめる。
fn read_write<J: JsEngine>(new: impl Fn() -> J) {
	let dir = tempfile::tempdir().unwrap();
	let program = program();

	for label in ["保存", "再読込", "保存"] {
		let store = FileStorage::new(dir.path().to_owned(), "test");
		let mut app = App::with_storage(new(), store);

		app.engine.apply_update(program.clone().into_update(1));
		let mut screen = Viewport::new(390.0, 844.0, 2.0);

		screen.color_scheme = ColorScheme::Dark;
		screen.keyboard_height = 210.0;
		app.engine.handle(Event::Viewport(screen));
		assert_eq!(app.texts(), ["開始 dark 210"]);
		press(&mut app, &format!("{label} 夜の本棚 🌙 dark 210"));
	}

	let mut unsupported = App::from_js(new());

	unsupported.engine.apply_update(program.into_update(1));
	assert_eq!(unsupported.texts(), ["開始 light 0"]);
	press(&mut unsupported, "unavailable light 0");
}

/// QuickJS の Promise とホストの起床通知を組み合わせる。
#[test]
fn storage_quickjs() {
	read_write(|| QuickJsEngine::new().unwrap());
}

/// JavaScriptCore を使う macOS と iOS でも同じ処理が成功する。
#[cfg(target_vendor = "apple")]
#[test]
fn storage_javascriptcore() {
	read_write(|| velix_js_jsc::JscEngine::new().unwrap());
}

/// 背面では完了を受け取らず、前面に戻ったときに一度だけ再開する。
#[test]
fn storage_waits_while_backgrounded() {
	let dir = tempfile::tempdir().unwrap();
	let store = FileStorage::new(dir.path().to_owned(), "test");
	let mut app = App::with_storage(QuickJsEngine::new().unwrap(), store);

	app.engine.apply_update(program().into_update(1));
	app.engine.frame();
	assert!(app.key("Tab") && app.key("Enter"));
	assert!(app.record.borrow().wake.is_some());
	app.engine.handle(Event::Lifecycle(Lifecycle::Background));
	assert!(app.record.borrow().wake.is_none());
	app.advance(500.0);
	assert_eq!(app.texts(), ["開始 light 0"]);
	app.engine.handle(Event::Lifecycle(Lifecycle::Active));
	assert!(app.record.borrow().wake.is_some());

	for _ in 0..200 {
		app.advance(5.0);

		if app.record.borrow().wake.is_none() {
			break;
		}

		std::thread::sleep(Duration::from_millis(1));
	}

	assert_eq!(app.texts(), ["保存 夜の本棚 🌙 light 0"]);
	assert!(app.record.borrow().wake.is_none());
}

/// 実際の二つの JS エンジンとキューを通し、最大サイズと同名作成の結果を調べる。
fn text_files<J: JsEngine>(new: impl Fn() -> J) {
	let dir = tempfile::tempdir().unwrap();
	let source = r#"
		import { Button, state } from "velix";
		import { FileSystem as disk } from "velix/device";

		/** 再起動をまたいで NUL と先頭の BOM を含む本文を照合する。 */
		export default function App() {
			const message = state("開始");
			/** 読み出した内容を画面やログに流さず、照合結果だけを表示する。 */
			async function check() {
				const key = "メモ🌸";
				const content = "\uFEFF\0" + "⚓".repeat(87380);
				try {
					const stored = await disk.readText(key);
					if (stored === null) {
						const a = disk.writeText(key, content);
						const b = disk.writeText(key, "別の値").catch(e => e.code);
						await a;
						message.value = await b === "exists" ? "保存" : "重複";
					} else {
						const names = await disk.list();
						await disk.writeText(key, "", { overwrite: true });
						const empty = await disk.readText(key);
						await disk.remove(key);
						const missing = await disk.readText(key);
						const ok = stored === content && names.join() === key && empty === "" && missing === null;
						message.value = ok ? "読込" : "不一致";
					}
				} catch (e) { message.value = e.code ?? "失敗"; }
			}
			return <Button onPress={check}>{message.value}</Button>;
		}
	"#;

	fs::write(dir.path().join("App.tsx"), source).unwrap();
	let app = Compiler::new(dir.path(), "App.tsx").build_all().unwrap();

	for expected in ["保存", "読込", "保存"] {
		let store = FileStorage::new(dir.path().to_owned(), "text");
		let mut test = App::with_storage(new(), store);

		test.engine.apply_update(app.clone().into_update(1));
		test.engine.frame();
		press(&mut test, expected);
	}
}

/// Android が利用する QuickJS でテキストファイルを読み書きする。
#[test]
fn files_quickjs() {
	text_files(|| QuickJsEngine::new().unwrap());
}

/// Apple の JavaScriptCore でも同じ内容を読み書きする。
#[cfg(target_vendor = "apple")]
#[test]
fn files_javascriptcore() {
	text_files(|| velix_js_jsc::JscEngine::new().unwrap());
}

/// SDK を介さない命令は Rust 側でも型、引数の数、名前、サイズを確かめる。
#[test]
fn rejects_invalid_file_requests() {
	let dir = tempfile::tempdir().unwrap();
	let store = FileStorage::new(dir.path().to_owned(), "text");
	let mut app = App::with_storage(QuickJsEngine::new().unwrap(), store);
	let raw = r#"
		const { commit } = globalThis.__velix;
		const errors = [];
		globalThis.__velix.deviceResult = ({ error }) => {
			errors.push(error);
			commit([["setText",2,errors.join(" ")]]);
		};
		commit([["create",1,"button"],["text",2,"待機"],["insert",1,2,null],["root",1],
			["storage",1,"listFiles",true], ["storage",2,"removeFile","../a"],
			["storage",3,"writeText","a",false], ["storage",4,"readText","a","extra"],
			["storage",5,"overwriteText","a","x".repeat(262145)]]);
	"#;

	app.update(vec![common::module("src/App.tsx", raw)], "");
	assert_eq!(
		app.texts().join(" "),
		"invalid invalid invalid invalid too_large"
	);
	assert!(!dir.path().join("VelixStorage").exists());
	assert!(app.errors().is_empty());
}
