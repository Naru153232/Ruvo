//! 開発中に失敗した更新で、未評価のモジュールや素材が以前の画面に混ざらないようにする。

mod common;

use common::{App, module};
use ruvo_platform::{Command, Event, Size};
use ruvo_protocol::{Asset, Update};

const ENTRY: &str = "src/App.tsx";
const IMAGE: &str = "src/logo.png";
const DRAW: &str = "globalThis.__ruvo.commit([
	['create',1,'view'],['root',1],['create',2,'image'],
	['prop',2,'src','ruvo-asset:src/logo.png'],['insert',1,2,null]
]);";

/// 更新前に評価していた場合も、更新中に初めて読んだ場合も、以前の依存を使って開く。
#[test]
fn previous_importer_sees_the_previous_data() {
	for preload in ["", "__import('page.ts');"] {
		let mut app = App::new();
		let entry = format!(
			"{preload}
			globalThis.__ruvo.onEvent((id, type) => {{
				if (type === 'keydown') {{
					__importAsync('page.ts').then(page => console.log(page.value));
				}}
			}});"
		);
		let page = "const data = __import('data.ts'); __export({value: () => data.value});";

		app.update(
			vec![
				module(ENTRY, &entry),
				module("page.ts", page),
				module("data.ts", "__export({value: () => 'old'});"),
			],
			"",
		);
		app.update(
			vec![
				module(ENTRY, "__import('page.ts'); throw new Error('broken');"),
				module("data.ts", "__export({value: () => 'new'});"),
			],
			"",
		);
		assert_eq!(app.errors().len(), 1);
		app.record.borrow_mut().logs.clear();
		app.key("x");
		assert_eq!(app.record.borrow().logs, ["old"], "{preload}");
	}
}

/// 失敗時は新しい予約・購読だけを解除し、成功後には同じモジュールを再度使える。
#[test]
fn first_evaluation_in_a_failed_update_is_disposed() {
	let mut app = App::new();
	let initial = "__import('active.ts');";
	let delayed = r#"
		setInterval(() => console.log("new timer"), 50);
		requestAnimationFrame(() => console.log("frame"));
		globalThis.__ruvo.onDispose(() => console.log("disposed"));
	"#;

	app.update(
		vec![
			module(ENTRY, initial),
			module(
				"active.ts",
				"setInterval(() => console.log('old timer'), 50);",
			),
			module("lazy.ts", delayed),
		],
		"",
	);
	app.update(
		vec![module(
			ENTRY,
			"__import('lazy.ts'); throw new Error('stop');",
		)],
		"",
	);
	assert_eq!(app.errors().len(), 1);
	app.advance(1000.0);
	let logs = app.record.borrow().logs.clone();

	assert_eq!(logs.iter().filter(|s| *s == "disposed").count(), 1);
	assert!(logs.iter().any(|s| s == "old timer"));
	assert!(!logs.iter().any(|s| s == "new timer" || s == "frame"));
	app.record.borrow_mut().logs.clear();
	app.update(vec![module(ENTRY, "__import('lazy.ts');")], "");
	app.advance(1000.0);
	let record = app.record.borrow();

	assert!(record.logs.iter().any(|s| s == "new timer"));
	assert_eq!(record.logs.iter().filter(|s| *s == "frame").count(), 1);
}

/// 失敗時の後処理が初めて読んだモジュールも、予約を止めて次の読み込みに備える。
#[test]
fn modules_loaded_by_cleanup_are_also_rolled_back() {
	let mut app = App::new();
	let initial = "globalThis.__ruvo.onEvent((id, type) => {
		if (type === 'keydown') {
			__importAsync('page.ts').then(page => console.log(page.value));
		}
	});";
	let page = "
		const value = __import('data.ts').value;
		setInterval(() => console.log('timer ' + value), 50);
		globalThis.__ruvo.onDispose(() => console.log('disposed ' + value));
		__export({value: () => value});";

	app.update(
		vec![
			module(ENTRY, initial),
			module("page.ts", page),
			module("data.ts", "__export({value: () => 'old'});"),
		],
		"",
	);
	app.update(
		vec![
			module(ENTRY, "__import('setup.ts'); throw new Error('broken');"),
			module(
				"setup.ts",
				"globalThis.__ruvo.onDispose(() => __import('page.ts'));",
			),
			module("data.ts", "__export({value: () => 'new'});"),
		],
		"",
	);
	assert_eq!(app.errors().len(), 1);
	app.advance(1000.0);
	let logs = std::mem::take(&mut app.record.borrow_mut().logs);

	assert_eq!(logs.iter().filter(|s| *s == "disposed new").count(), 1);
	assert!(!logs.iter().any(|s| s == "timer new"));
	app.key("x");
	assert_eq!(app.record.borrow().logs, ["old"]);
}

/// モジュール自身の評価が途中で失敗しても、以前の世代にはその失敗を残さない。
#[test]
fn failed_first_evaluation_can_run_again() {
	let mut app = App::new();
	let initial = "globalThis.__ruvo.onEvent((id, type) => {
		if (type === 'keydown') {
			__importAsync('page.ts').then(m => console.log(m.n), () => console.log('failed'));
		}
	});";
	let page = "const n = __import('data.ts').n;
		if (!n) { throw 0; }
		__export({n: () => n});";

	app.update(
		vec![
			module(ENTRY, initial),
			module("page.ts", page),
			module("data.ts", "__export({n: () => 1});"),
		],
		"",
	);
	app.update(
		vec![
			module(ENTRY, "__import('page.ts');"),
			module("data.ts", "__export({n: () => 0});"),
		],
		"",
	);
	assert_eq!(app.errors().len(), 1);
	app.record.borrow_mut().logs.clear();
	app.key("x");
	assert_eq!(app.record.borrow().logs, ["1"]);
}

/// 更新に含める画像のデータを用意する。
fn asset(bytes: &[u8]) -> Asset {
	Asset {
		id: IMAGE.into(),
		data: bytes.to_vec(),
	}
}

/// 以前の画像が表示済みの画面を作る。
fn displayed() -> App {
	let mut app = App::new();

	app.engine.apply_update(Update {
		entry: ENTRY.into(),
		modules: vec![module(ENTRY, DRAW)],
		assets: vec![asset(b"before")],
		..Default::default()
	});
	app.engine.handle(Event::ImageLoaded {
		id: 1,
		result: Ok(Size {
			width: 20.0,
			height: 20.0,
		}),
	});
	assert!(app.errors().is_empty());
	assert!(showing_previous_image(&mut app));
	app
}

/// 画像の差し替えが始まっていないことを、描画結果とホストの記録で調べる。
fn showing_previous_image(app: &mut App) -> bool {
	let shown = app
		.engine
		.frame()
		.commands
		.iter()
		.any(|command| matches!(command, Command::Image { id: 1, .. }));
	let record = app.record.borrow();

	shown && record.images.len() == 1 && record.released_images.is_empty()
}

/// JS の失敗後、素材の差分が再送されなくても、修正したコードと一緒に反映する。
#[test]
fn changed_assets_wait_for_a_successful_script() {
	for code in ["throw new Error('broken');", "if ("] {
		for full_assets in [false, true] {
			let mut app = displayed();

			app.engine.apply_update(Update {
				entry: ENTRY.into(),
				modules: vec![module(ENTRY, code)],
				assets: vec![asset(b"after")],
				full_assets,
				..Default::default()
			});
			assert_eq!(app.errors().len(), 1);
			assert!(showing_previous_image(&mut app));
			app.update(vec![module(ENTRY, "const fixed = true;")], "");
			let record = app.record.borrow();

			assert_eq!(
				record.images,
				[(1, b"before".to_vec()), (2, b"after".to_vec())]
			);
			assert_eq!(record.released_images, [1]);
		}
	}
}

/// 失敗が続いても保留した素材の中間状態を展開せず、再接続や削除後の再追加を反映する。
#[test]
fn pending_asset_revisions_are_coalesced() {
	for full_assets in [false, true] {
		let mut app = displayed();

		for (assets, removed) in [
			(vec![asset(b"intermediate")], vec![]),
			(vec![], vec![IMAGE.to_string()]),
		] {
			app.engine.apply_update(Update {
				entry: ENTRY.into(),
				modules: vec![module(ENTRY, "throw new Error('broken');")],
				assets,
				removed,
				full_assets,
				..Default::default()
			});
			assert!(showing_previous_image(&mut app));
		}

		app.engine.apply_update(Update {
			entry: ENTRY.into(),
			modules: vec![module(ENTRY, "const fixed = true;")],
			assets: vec![asset(b"latest")],
			..Default::default()
		});
		let record = app.record.borrow();

		assert_eq!(
			record.images,
			[(1, b"before".to_vec()), (2, b"latest".to_vec())]
		);
		assert_eq!(record.released_images, [1]);
	}
}
