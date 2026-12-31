//! 評価済みのモジュールを共有したまま、予約と取消を更新の成否に合わせる。

mod common;

use common::{App, module};
use ruvo_platform::Event;
use ruvo_protocol::Update;

/// 評価済みの共有モジュールを通して予約と取消を行う。描画前に続けて更新する。
fn shared_timers() -> App {
	let mut app = App::new();
	let shared = r#"
		Date.now = () => 0;
		const once = setTimeout(() => console.log("前の一度"), 5);
		const timer = setInterval(() => console.log("前の繰り返し"), 10);
		const frame = requestAnimationFrame(() => console.log("前の描画"));

		// 呼び出した版の予約をまとめて作る。
		function start(label) {
			setTimeout(() => console.log(label + "の一度"), 5);
			setInterval(() => console.log(label + "の繰り返し"), 10);
			requestAnimationFrame(() => console.log(label + "の描画"));
		}

		// 予約の種類をまたいで取消を頼む。
		function stop() {
			clearTimeout(timer);
			clearInterval(once);
			cancelAnimationFrame(frame);
		}

		__export({start: () => start, stop: () => stop, timer: () => timer});
	"#;
	let lazy = r#"
		const shared = __import("shared.ts");
		shared.start("後");
		shared.stop();
		globalThis.__ruvo.onDispose(() => shared.start("破棄"));
	"#;

	app.engine.apply_update(Update {
		entry: "src/App.tsx".into(),
		modules: vec![
			module("src/App.tsx", "__import('shared.ts');"),
			module("shared.ts", shared),
			module("lazy.ts", lazy),
		],
		..Default::default()
	});
	app
}

/// 以前の予約の取消と、遅延読み込みや後処理での予約を一緒に巻き戻す。
#[test]
fn failed_update_restores_timers_requested_via_shared_functions() {
	let mut app = shared_timers();

	app.engine.apply_update(Update {
		entry: "src/App.tsx".into(),
		modules: vec![module(
			"src/App.tsx",
			"__import('lazy.ts'); throw Error('停止');",
		)],
		..Default::default()
	});
	assert_eq!(app.errors().len(), 1);
	app.record.borrow_mut().logs.clear();
	app.engine.handle(Event::MemoryWarning);
	app.advance(1000.0);
	app.advance(1000.0);

	assert_eq!(
		app.record.borrow().logs,
		["前の一度", "前の繰り返し", "前の描画", "前の繰り返し"]
	);

	app.record.borrow_mut().logs.clear();
	app.update(vec![module("src/App.tsx", "__import('lazy.ts');")], "");
	app.advance(1000.0);
	assert_eq!(
		app.record.borrow().logs,
		["後の描画", "後の一度", "後の繰り返し"]
	);
}

/// 初回の描画前に成功した更新では、以前のタイマーと描画予約の取消を有効にする。
#[test]
fn successful_update_cancels_previous_shared_timers() {
	let mut app = shared_timers();

	app.update(vec![module("src/App.tsx", "__import('lazy.ts');")], "");
	app.advance(1000.0);
	assert_eq!(
		app.record.borrow().logs,
		["後の描画", "後の一度", "後の繰り返し"]
	);
}

/// 別モジュールの予約とホストに直接頼んだ予約を区別し、後者の破棄処理はその場で有効にする。
#[test]
fn rollback_respects_the_owner_of_an_explicit_cancellation() {
	let mut app = shared_timers();
	let code = r#"
		clearInterval(__import("shared.ts").timer);
		const timer = globalThis.setInterval(() => console.log("直接"), 1);
		globalThis.__ruvo.onDispose(() => clearInterval(timer));
		throw Error("停止");
	"#;

	app.update(vec![module("src/App.tsx", code)], "");
	assert_eq!(app.errors().len(), 1);
	app.record.borrow_mut().logs.clear();
	app.advance(1000.0);
	assert_eq!(app.record.borrow().logs, ["前の一度", "前の繰り返し"]);
}

/// 共有関数が予約した処理と、描画中の再予約は、呼び出した版に合わせて終了する。
#[test]
fn timers_created_by_a_shared_function_follow_the_calling_module() {
	let mut app = App::new();
	let shared = r#"
		Date.now = () => 0;
		setInterval(() => console.log("共有"), 10);

		// 呼び出した版の予約をまとめて作る。
		function start(label) {
			setInterval(() => console.log(label), 20);
			requestAnimationFrame(() => {
				setInterval(() => console.log(label + "再予約"), 30);
				requestAnimationFrame(() => console.log(label + "描画"));
			});
		}

		__export({start: () => start});
	"#;

	app.update(
		vec![
			module("src/App.tsx", "__import('shared.ts').start('前');"),
			module("shared.ts", shared),
		],
		"",
	);
	app.update(
		vec![module("src/App.tsx", "__import('shared.ts').start('後');")],
		"",
	);
	app.advance(1000.0);
	assert_eq!(
		app.record.borrow().logs,
		["共有", "後", "後再予約", "後描画"]
	);
	app.record.borrow_mut().logs.clear();
	app.update(vec![module("src/App.tsx", "__import('shared.ts');")], "");
	app.advance(1000.0);
	assert_eq!(app.record.borrow().logs, ["共有"]);
}
