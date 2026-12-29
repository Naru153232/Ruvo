//! 開発時の切断中に取り除かれた CSS とモジュールの寿命を調べる。
mod common;
use common::{App, module};
use ruvo_compiler::Compiler;
use ruvo_protocol::{Style, Update};
use std::fs;

/// 接続したままの経路と、再接続で最新の全件を受け取る経路を比較する。
#[test]
fn reconnect_after_removal() {
	let temp = tempfile::tempdir().unwrap();
	let root = temp.path();
	let entry = "App.tsx";
	let body = r#"
		import { View, Text } from "ruvo";
		export default function App() {
			return <View><Text>new</Text><View className="old" /></View>;
		}
	"#;

	fs::write(
		root.join("old.css"),
		".old{width:31px;height:17px;background-color:red}",
	)
	.unwrap();
	fs::write(
		root.join("clock.ts"),
		"setInterval(()=>console.log('old clock'), 100);",
	)
	.unwrap();
	fs::write(
		root.join(entry),
		format!("import './old.css';import './clock';\n{body}"),
	)
	.unwrap();
	let mut compiler = Compiler::new(root, entry);
	let mut first = compiler.build_all().unwrap().into_update(1);
	first.full_assets = true;
	let mut connected = App::new();
	let mut rejoined = App::new();

	for app in [&mut connected, &mut rejoined] {
		app.engine.apply_update(first.clone());
		assert!(app.boxes().iter().any(|b| b[2] == 31.0 && b[3] == 17.0));
		assert!(app.errors().is_empty(), "{:?}", app.errors());
		app.record.borrow_mut().logs.clear();
	}

	fs::write(root.join(entry), body).unwrap();
	let diff = compiler
		.apply_changes(&[entry.into()])
		.unwrap()
		.into_update(2);
	assert!(diff.removed.iter().any(|id| id == "clock.ts"));
	assert!(!diff.is_snapshot());
	connected.engine.apply_update(diff);

	// CLI の接続処理では、切断中に消えた ID は送らない。
	let mut all = compiler.snapshot().unwrap().into_update(2);
	all.full_assets = true;
	assert!(all.is_snapshot() && all.removed.is_empty() && all.styles.is_empty());
	rejoined.engine.apply_update(all);

	for app in [&mut connected, &mut rejoined] {
		assert_eq!(app.record.borrow().wake, None);
		app.advance(1000.0);
		assert!(app.errors().is_empty(), "{:?}", app.errors());
		assert!(app.boxes().is_empty());
		assert!(app.record.borrow().logs.is_empty());
		assert_eq!(app.texts(), ["new"]);
	}
}

/// 素材だけの再送と空の差分では、以前の JS とスタイルを残す。
#[test]
fn asset_only_refresh_preserves_code_and_styles() {
	let mut app = App::with_ops(
		"['create',1,'view'],['create',2,'view'],['insert',1,2,null],['root',1]",
		"view > view {width:31px;height:17px;background-color:red}",
	);

	let before = app.boxes();

	assert!(!before.is_empty());
	for full_assets in [true, false] {
		let update = Update {
			entry: "src/App.tsx".into(),
			full_assets,
			..Default::default()
		};

		assert!(!update.is_snapshot());
		app.engine.apply_update(update);
		assert!(app.errors().is_empty(), "{:?}", app.errors());
		assert_eq!(app.boxes(), before);
	}
}

/// 接続中に構文エラーになっても、全件から外れた依存は修正後に片付ける。
#[test]
fn removal_survives_a_syntax_error() {
	let mut app = App::new();
	let entry = "src/App.tsx";

	app.update(
		vec![
			module("clock.ts", "setInterval(() => console.log('古い'), 100);"),
			module(entry, "__import('clock.ts');"),
		],
		"",
	);
	assert!(app.record.borrow().wake.is_some());
	app.engine.apply_update(Update {
		entry: entry.into(),
		modules: vec![module(entry, "if (")],
		full_assets: true,
		..Default::default()
	});
	assert_eq!(app.errors().len(), 1);
	assert!(app.record.borrow().wake.is_some());
	app.update(vec![module(entry, "const fixed = true;")], "");
	assert_eq!(app.record.borrow().wake, None);
}

/// 失敗した全件と削除差分は直前の見た目を保ち、修正の差分に CSS がなくても反映する。
#[test]
fn styles_wait_for_successful_code() {
	for full_assets in [true, false] {
		let mut app = App::with_ops(
			"['create',1,'view'],['create',2,'view'],['insert',1,2,null],['root',1]",
			"view > view {width:31px;height:17px;background-color:red}",
		);
		let before = app.boxes();
		let entry = "src/App.tsx";

		assert!(!before.is_empty());
		app.engine.apply_update(Update {
			entry: entry.into(),
			modules: vec![module(entry, "if (")],
			full_assets,
			removed: if full_assets {
				Vec::new()
			} else {
				vec!["src/App.css".into()]
			},
			..Default::default()
		});
		assert_eq!(app.errors().len(), 1);
		assert_eq!(app.boxes(), before);
		app.update(vec![module(entry, "const fixed = true;")], "");
		assert!(app.boxes().is_empty());
	}
}

/// 再接続時の評価が失敗した場合も、保留した一覧とその後の削除を一緒に反映する。
#[test]
fn styles_merge_with_deletions_on_retry() {
	let mut app = App::with_ops(
		"['create',1,'view'],['create',2,'view'],['insert',1,2,null],['root',1]",
		"view > view {width:31px;height:17px;background-color:red}",
	);
	let entry = "src/App.tsx";
	let before = app.boxes();

	app.engine.apply_update(Update {
		entry: entry.into(),
		modules: vec![module(entry, "throw new Error('retry');")],
		full_assets: true,
		styles: vec![
			Style {
				id: "new.css".into(),
				css: "view > view {width:42px;height:18px;background-color:blue}".into(),
			},
			Style {
				id: "override.css".into(),
				css: "view > view {width:99px}".into(),
			},
		],
		..Default::default()
	});
	assert_eq!(app.errors().len(), 1);
	assert_eq!(app.boxes(), before);
	app.engine.apply_update(Update {
		entry: entry.into(),
		modules: vec![module(entry, "const fixed = true;")],
		removed: vec!["override.css".into()],
		..Default::default()
	});
	assert!(app.boxes().iter().any(|b| b[2] == 42.0 && b[3] == 18.0));
}
