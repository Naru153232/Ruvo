//! スクロール中の読み上げ情報の更新を、手動の時計と共通ホストで確かめる。

mod common;

use common::App;
use ruvo_platform::{Event, WheelEvent};

/// 高さ 300 の画面に、フォーカスできるボタンを 30 行並べる。
fn list() -> App {
	let rows = (2..32)
		.map(|id| format!("['create',{id},'button'],['insert',1,{id},null]"))
		.collect::<Vec<_>>()
		.join(",");
	let operations = format!("['create',1,'view'],['root',1],{rows}");

	App::with_ops(
		&operations,
		"view{overflow:auto}button{height:50px;flex-shrink:0}",
	)
}

/// スクロールが起きたフレームを描く。
fn scroll(app: &mut App) {
	assert!(app.engine.handle(Event::Wheel(WheelEvent {
		x: 10.0,
		y: 10.0,
		delta_x: 0.0,
		delta_y: 15.0,
	})));
	app.engine.frame();
}

/// 移動が続いていても最初の延期から 1 秒で更新し、次の移動は再びまとめる。
#[test]
fn refreshes_during_continuous_scroll() {
	let mut app = list();
	let y = app.engine.semantics()[0].bounds.y;
	let mut updates = Vec::new();

	for step in 0..50 {
		app.advance(100.0);
		scroll(&mut app);

		if !app.engine.defer_semantics() {
			updates.push(step);
		}
	}

	assert_eq!(y - app.engine.semantics()[0].bounds.y, 750.0);
	assert_eq!(updates, [10, 21, 32, 43]);
	assert_eq!(app.record.borrow().wake, Some(5150.0));
	app.advance(150.0);
	assert!(!app.engine.defer_semantics());
	assert_eq!(app.record.borrow().wake, None);
}

/// 次に移動する前に上限に達するときは、通常の待ち時間を短くする。
#[test]
fn schedules_the_deadline_even_between_wheel_events() {
	let mut app = list();

	for _ in 0..10 {
		scroll(&mut app);
		assert!(app.engine.defer_semantics());
		app.advance(95.0);
	}

	assert_eq!(app.record.borrow().wake, Some(1000.0));
	app.record.borrow_mut().frame_requested = false;
	app.advance(50.0);
	assert!(app.record.borrow().frame_requested);
	assert!(!app.engine.defer_semantics());
}

/// 移動と同じフレームでフォーカスが移った場合は、前の通知の予約を取り消してすぐ反映する。
#[test]
fn focus_changes_are_not_delayed() {
	let mut app = list();

	scroll(&mut app);
	assert!(app.engine.defer_semantics());
	scroll(&mut app);
	assert!(app.key("Tab"));
	app.engine.frame();
	assert!(app.engine.semantics().iter().any(|node| node.focused));
	assert!(!app.engine.defer_semantics());
	assert_eq!(app.record.borrow().wake, None);
}
