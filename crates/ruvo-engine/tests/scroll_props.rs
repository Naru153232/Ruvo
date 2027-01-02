//! ScrollView の属性(`scrollEnabled`、吸着、イベント、`ref` の操作)を確認する。

mod common;

use common::App;
use ruvo_platform::{Event, PointerKind, PointerPhase, WheelEvent};

/// 高さ100の一覧に、高さ50の行を10個置く。`extra` は一覧に足す操作。
fn list(extra: &str) -> App {
	let mut code = "const v = globalThis.__ruvo;\n\
		v.commit([['create',99,'view'],['create',1,'view'],['prop',1,'class','list'],\
		['insert',99,1,null],['root',99]"
		.to_owned();

	for id in 2..12 {
		code += &format!(",['create',{id},'view'],['insert',1,{id},null]");
	}

	code += &format!("{extra}]);\n");
	code += "v.onEvent((id, type) => {\n\
		if (type.startsWith('scroll') || type.startsWith('momentum') || type === 'contentsizechange')\n\
		console.log(type);\n\
	});";

	let mut app = App::new();

	app.update(
		vec![common::module("src/App.tsx", &code)],
		".list{height:100px;overflow:auto} .list>view{height:50px;flex-shrink:0;background:red}",
	);
	assert_eq!(app.errors(), Vec::<String>::new());
	app
}

/// ホイールを回す。
fn wheel(app: &mut App, delta_y: f32) -> bool {
	app.engine.handle(Event::Wheel(WheelEvent {
		x: 10.0,
		y: 10.0,
		delta_x: 0.0,
		delta_y,
	}))
}

/// 指で `distance` だけ上へゆっくり動かして離し、動きが止まるまで進める。
fn swipe(app: &mut App, distance: f32) {
	app.pointer(PointerKind::Touch, PointerPhase::Down, 10.0, 90.0);
	app.advance(16.0);
	app.pointer(
		PointerKind::Touch,
		PointerPhase::Move,
		10.0,
		90.0 - distance,
	);
	// 指を止めてから離すと、慣性は付かない。
	app.advance(100.0);
	app.pointer(PointerKind::Touch, PointerPhase::Up, 10.0, 90.0 - distance);

	for _ in 0..100 {
		app.advance(16.0);
		app.engine.frame();
	}
}

/// 一番上の行の位置。
fn top(app: &mut App) -> f32 {
	app.boxes()[0][1]
}

#[test]
fn scroll_enabled_false_ignores_the_wheel() {
	let mut app = list(",['prop',1,'scrollEnabled',false]");

	assert!(!wheel(&mut app, 30.0));
	assert_eq!(top(&mut app), 0.0);
}

#[test]
fn paging_and_interval_snap_after_release() {
	let mut app = list(",['prop',1,'pagingEnabled',true]");

	swipe(&mut app, 60.0);
	assert_eq!(top(&mut app), 0.0, "半分より先は次のページ");
	assert_eq!(app.boxes().len(), 2);

	let mut app = list(",['prop',1,'snapToInterval',75]");

	swipe(&mut app, 60.0);
	// 75 の位置では、2行目の上が25だけ隠れる。
	assert_eq!(top(&mut app), -25.0);
}

#[test]
fn drag_events_are_reported() {
	let mut app = list("");

	swipe(&mut app, 60.0);

	let logs = app.record.borrow().logs.clone();

	assert_eq!(logs.first().map(String::as_str), Some("scrollbegindrag"));
	assert!(logs.iter().any(|log| log == "scrollenddrag"), "{logs:?}");
}

#[test]
fn content_offset_and_content_size() {
	let mut app =
		list(",['prop',1,'data-ruvo-content-size',true],['prop',1,'contentOffset','0,50']");

	app.advance(16.0);
	assert_eq!(top(&mut app), 0.0);
	assert_eq!(app.boxes().len(), 2);
	assert!(
		app.record
			.borrow()
			.logs
			.iter()
			.any(|log| log == "contentsizechange")
	);
}

#[test]
fn content_size_is_the_content_even_when_it_fits() {
	let mut app = App::new();
	let code = "const v = globalThis.__ruvo;\n\
		v.onEvent((id, type, payload) => {\n\
		if (type === 'contentsizechange') console.log(String(payload.height));\n\
		});\n\
		v.commit([['create',99,'view'],['create',1,'view'],['prop',1,'class','list'],\
		['prop',1,'data-ruvo-content-size',true],['create',2,'view'],['prop',2,'style','height:50px'],\
		['insert',1,2,null],['insert',99,1,null],['root',99]]);";

	app.update(
		vec![common::module("src/App.tsx", code)],
		".list{height:200px;overflow:auto}",
	);
	app.engine.frame();
	assert_eq!(app.record.borrow().logs, ["50"]);
}

#[test]
fn unmounting_in_momentum_end_does_not_break_a_command() {
	let mut app = App::new();
	let code = "const v = globalThis.__ruvo;\n\
		v.onEvent((id, type) => {\n\
		if (type === 'momentumscrollend') v.commit([['remove',1]]);\n\
		if (type === 'momentumscrollbegin') v.commit([['command',1,'scrollTo',null,0,false]]);\n\
		});\n\
		v.commit([['create',99,'view'],['create',1,'view'],['prop',1,'class','list'],\
		['create',2,'view'],['prop',2,'style','height:500px;flex-shrink:0'],\
		['insert',1,2,null],['insert',99,1,null],['root',99]]);";

	app.update(
		vec![common::module("src/App.tsx", code)],
		".list{height:100px;overflow:auto}",
	);
	app.pointer(PointerKind::Touch, PointerPhase::Down, 10.0, 90.0);
	app.advance(16.0);
	app.pointer(PointerKind::Touch, PointerPhase::Move, 10.0, 30.0);
	app.pointer(PointerKind::Touch, PointerPhase::Up, 10.0, 30.0);

	for _ in 0..5 {
		app.advance(16.0);
		app.engine.frame();
	}

	assert_eq!(app.errors(), Vec::<String>::new());
}

/// スクロールバーが消えるまでの時間を、アプリの CSS の変数で変えられる。
#[test]
fn scrollbar_fade_follows_the_variables() {
	let vars = ",['prop',1,'style',\
		'--ruvo-scrollbar-fade-delay:100ms;--ruvo-scrollbar-fade-duration:0ms']";

	for (extra, remains) in [("", true), (vars, false)] {
		let mut app = list(extra);

		app.record.borrow_mut().bars = true;
		wheel(&mut app, 20.0);
		app.advance(16.0);
		let bars = |app: &mut App| app.boxes().iter().filter(|rect| rect[2] == 4.0).count();

		assert_eq!(bars(&mut app), 1);
		app.advance(400.0);
		assert_eq!(bars(&mut app), usize::from(remains), "{extra}");
	}
}
