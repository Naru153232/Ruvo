//! 開発中のモジュール差し替え時に、現在の世代だけが通知と時刻を受け取るか確かめる。
mod common;

use common::{App, module};

/// 予約までの実時間にかかわらず、ホストに伝えた期限までテスト時計を進める。
fn advance_to_timer(app: &mut App) {
	let wait = {
		let record = app.record.borrow();

		record.wake.expect("タイマーの期限") - record.now
	};

	assert!(wait >= 0.0);
	app.advance(wait);
}

/// タイマーを登録した評価で失敗しても、以前の版の処理だけが残る。
#[test]
fn only_committed_timers_run() {
	for offset in [0, 50] {
		check_committed_timers(offset);
	}
}

/// 初回の登録直前に遅れを入れ、世代の切り替えだけに依存することを確かめる。
fn check_committed_timers(offset: u32) {
	let mut app = App::new();
	let entry = "src/App.tsx";

	let initial = format!(
		"const now = Date.now; Date.now = () => now() + {offset}; \
		 setInterval(() => console.log('前'), 30); Date.now = now;"
	);

	app.update(vec![module(entry, &initial)], "");
	app.update(
		vec![module(
			entry,
			"setInterval(() => console.log('失敗'), 10); throw Error('失敗');",
		)],
		"",
	);
	assert_eq!(app.errors().len(), 1);
	app.record.borrow_mut().logs.clear();
	advance_to_timer(&mut app);
	assert_eq!(app.record.borrow().logs, ["前"]);
	app.update(
		vec![module(entry, "setInterval(() => console.log('後'), 30);")],
		"",
	);
	advance_to_timer(&mut app);
	assert_eq!(app.record.borrow().logs, ["前", "後"]);
	app.update(vec![module(entry, "const count = 1;")], "");
	app.advance(70.0);
	assert_eq!(app.record.borrow().wake, None);
	assert_eq!(app.record.borrow().logs, ["前", "後"]);
}

/// 置き換えるモジュールにある予約だけを取り消す。
#[test]
fn keeps_unchanged_dependencies_and_releases_old_frames() {
	let mut app = App::new();
	let entry = "src/App.tsx";

	app.update(
		vec![
			module(
				"src/shared.ts",
				"setTimeout(() => console.log('共有'), 20);",
			),
			module(
				entry,
				"__import('src/shared.ts'); requestAnimationFrame(() => requestAnimationFrame(() => console.log('前')));",
			),
		],
		"",
	);
	app.update(
		vec![module(
			entry,
			"__import('src/shared.ts'); requestAnimationFrame(() => console.log('後'));",
		)],
		"",
	);
	advance_to_timer(&mut app);
	let mut logs = app.record.borrow().logs.clone();

	logs.sort();
	assert_eq!(logs, ["共有", "後"]);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}

/// 再評価のたびにトップレベルの購読を更新し、宣言が消えた状態は次に復元しない。
#[test]
fn module_subscriptions_and_state_follow_the_committed_source() {
	use ruvo_compiler::Compiler;
	use ruvo_platform::{Event, Lifecycle};
	use std::fs;

	let dir = tempfile::tempdir().unwrap();
	let root = dir.path();
	let entry = "src/App.tsx";

	fs::create_dir(root.join("src")).unwrap();
	let source = r#"
		import { Text, state, onAppEvent, effect } from "ruvo";
		import { report } from "./shared";
		const count = state(1);
		onAppEvent("pause", report);
		onAppEvent("pause", () => count.value++);
		effect(() => console.log("A=" + count.value));
		export default function App() { return <Text>{count.value}</Text> }
	"#;

	fs::write(root.join(entry), source).unwrap();
	fs::write(
		root.join("src/shared.ts"),
		r#"export function report() { console.log("共有") }"#,
	)
	.unwrap();
	let mut compiler = Compiler::new(root, entry);
	let mut app = App::new();

	app.engine
		.apply_update(compiler.build_all().unwrap().into_update(1));
	let mut change = |app: &mut App, rev, code: &str| {
		fs::write(root.join(entry), code).unwrap();
		let delta = compiler
			.apply_changes(&[entry.into()])
			.unwrap()
			.into_update(rev);

		app.engine.apply_update(delta);
	};
	let pause = |app: &mut App| {
		app.record.borrow_mut().logs.clear();
		app.engine.handle(Event::Lifecycle(Lifecycle::Background));
		app.engine.handle(Event::Lifecycle(Lifecycle::Active));
		app.record.borrow().logs.clone()
	};

	assert_eq!(pause(&mut app), ["共有", "A=2"]);
	change(&mut app, 2, &source.replace("A=", "B="));
	assert_eq!(pause(&mut app), ["共有", "B=3"]);
	change(&mut app, 3, &format!("{source}\nthrow new Error('停止');"));
	assert_eq!(app.errors().len(), 1);
	assert_eq!(pause(&mut app), ["共有", "B=4"]);
	change(
		&mut app,
		4,
		r#"import { Text } from "ruvo";
		export default function App() { return <Text>完了</Text> }"#,
	);
	assert!(pause(&mut app).is_empty());
	assert_eq!(app.texts(), ["完了"]);
	change(&mut app, 5, source);
	assert_eq!(app.texts(), ["1"]);
	assert_eq!(pause(&mut app), ["共有", "A=2"]);
}
