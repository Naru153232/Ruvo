//! スクロールが、指を離した後と途中で邪魔された後に、止まるべき位置まで動くかを確認する。

mod common;

use common::App;
use ruvo_platform::{
	Event, KeyEvent, PointerEvent, PointerKind, PointerPhase, Viewport, WheelEvent, WheelPhase,
};

/// 横にめくるページ(1)に、縦に動く一覧(2 から 4)を並べる。5 は外のボタン。
const PAGES: &str = "['create',99,'view'],['root',99],['create',5,'button'],\
	['create',1,'view'],['prop',1,'class','pager'],['prop',1,'pagingEnabled',true],\
	['create',2,'view'],['create',3,'view'],['create',4,'view'],\
	['prop',2,'class','page'],['prop',3,'class','page'],['prop',4,'class','page'],\
	['create',12,'view'],['create',13,'view'],['create',14,'view'],\
	['prop',12,'class','tall p12'],['prop',13,'class','tall p13'],['prop',14,'class','tall p14'],\
	['insert',2,12,null],['insert',3,13,null],['insert',4,14,null],\
	['insert',1,2,null],['insert',1,3,null],['insert',1,4,null],\
	['insert',99,1,null],['insert',99,5,null]";
const CSS: &str = ".pager{width:50vw;height:100px;overflow-x:auto;flex-direction:row}\
	.page{width:50vw;height:100px;flex-shrink:0;overflow-y:auto}\
	.tall{flex-shrink:0;background:red} .p12{height:500px}\
	.p13{height:600px} .p14{height:700px} button{height:40px}";

/// ページを置き、`scroll` 以外の通知を記録する。画面の幅は 200 なので、ページの幅は 100 になる。
fn pages(extra: &str) -> App {
	pages_with(extra, "")
}

/// [`pages`] に加えて、通知のたびに `react` を動かす。`left` は横の位置。
fn pages_with(extra: &str, react: &str) -> App {
	let code = format!(
		"const v = globalThis.__ruvo;\n\
		v.onEvent((id, type, payload) => {{\n\
		const left = type === 'scroll' && id === 1 ? payload.left : 0;\n\
		{react}\n\
		if (type !== 'scroll' && /scroll|press|click|refresh/.test(type)) \
		console.log(id + ' ' + type);\n\
		}});\n\
		v.commit([{PAGES}{extra}]);"
	);
	let mut app = App::new();

	resize(&mut app, 200.0);
	app.update(vec![common::module("src/App.tsx", &code)], CSS);
	assert_eq!(app.errors(), Vec::<String>::new());
	app.engine.frame();
	app
}

/// 画面の幅を変える。
fn resize(app: &mut App, width: f32) {
	app.engine
		.handle(Event::Viewport(Viewport::new(width, 300.0, 1.0)));
}

/// 指の1つの操作を送る。
fn touch(app: &mut App, id: u64, phase: PointerPhase, x: f32, y: f32) {
	app.engine.handle(Event::Pointer(PointerEvent {
		id,
		phase,
		kind: PointerKind::Touch,
		button: Default::default(),
		x,
		y,
		modifiers: Default::default(),
		pen: Default::default(),
	}));
}

/// `count` 枚の画面を進める。
fn run(app: &mut App, count: usize) {
	for _ in 0..count {
		app.advance(16.0);
		app.engine.frame();
	}
}

/// 指で `from` から `to` まで引く。離しはしない。`rest` は止めておく時間。
fn drag(app: &mut App, from: [f32; 2], to: [f32; 2], rest: f64) {
	touch(app, 1, PointerPhase::Down, from[0], from[1]);

	for step in 1..=4 {
		let part = step as f32 / 4.0;

		app.advance(16.0);
		touch(
			app,
			1,
			PointerPhase::Move,
			from[0] + (to[0] - from[0]) * part,
			from[1] + (to[1] - from[1]) * part,
		);
	}

	app.advance(rest);
}

/// 枠にぴったり合っているページの番号。途中で止まっていれば `None`。
fn page(app: &mut App) -> Option<usize> {
	app.engine.frame();
	let shown = app
		.boxes()
		.into_iter()
		.find(|area| area[0] == 0.0 && area[3] >= 500.0)?;

	Some((shown[3] - 500.0) as usize / 100)
}

/// ためた通知を取り出す。
fn logs(app: &mut App) -> Vec<String> {
	std::mem::take(&mut app.record.borrow_mut().logs)
}

/// 縦の一覧の上で横に払っても、次のページの位置で止まり、止まったことを伝える。
#[test]
fn flicks_over_an_inner_list_turn_the_page() {
	let mut app = pages("");

	drag(&mut app, [90.0, 50.0], [60.0, 50.0], 0.0);
	touch(&mut app, 1, PointerPhase::Up, 60.0, 50.0);
	run(&mut app, 100);
	assert_eq!(page(&mut app), Some(1));
	assert_eq!(
		logs(&mut app),
		[
			"1 scrollbegindrag",
			"1 scrollenddrag",
			"1 momentumscrollbegin",
			"1 momentumscrollend"
		]
	);
}

/// OS に指を取られても、背面へ回っても、ページの途中で止まらない。
#[test]
fn cancelled_drags_settle_on_a_page() {
	for focus in [false, true] {
		let mut app = pages("");

		drag(&mut app, [90.0, 50.0], [60.0, 50.0], 100.0);

		match focus {
			true => {
				app.engine.handle(Event::WindowFocus(false));
			}
			false => touch(&mut app, 1, PointerPhase::Cancel, 60.0, 50.0),
		}

		run(&mut app, 100);
		assert_eq!(page(&mut app), Some(0), "{focus}");
		assert!(logs(&mut app).contains(&"1 scrollenddrag".to_owned()));
	}
}

/// めくれている途中で触れて止めても、離すとページの位置まで動く。中のボタンは押さない。
#[test]
fn touching_a_turning_page_does_not_leave_it_between() {
	let mut app = pages(",['create',6,'button'],['prop',6,'class','p12'],['insert',13,6,null]");

	drag(&mut app, [90.0, 50.0], [60.0, 50.0], 0.0);
	touch(&mut app, 1, PointerPhase::Up, 60.0, 50.0);
	run(&mut app, 3);
	assert_eq!(page(&mut app), None);
	logs(&mut app);
	touch(&mut app, 1, PointerPhase::Down, 80.0, 50.0);
	run(&mut app, 10);
	assert_eq!(page(&mut app), None, "触れている間は止まる");
	touch(&mut app, 1, PointerPhase::Up, 80.0, 50.0);
	assert!(!logs(&mut app).iter().any(|log| log.ends_with("click")));
	run(&mut app, 100);
	assert_eq!(page(&mut app), Some(1));
}

/// めくれている途中で外のボタンを押しても、ページは止まらず、ボタンは押せる。
#[test]
fn presses_outside_do_not_stop_the_page() {
	let mut app = pages("");

	drag(&mut app, [90.0, 50.0], [60.0, 50.0], 0.0);
	touch(&mut app, 1, PointerPhase::Up, 60.0, 50.0);
	run(&mut app, 3);
	touch(&mut app, 2, PointerPhase::Down, 50.0, 120.0);
	run(&mut app, 100);
	assert_eq!(page(&mut app), Some(1));
	touch(&mut app, 2, PointerPhase::Up, 50.0, 120.0);
	assert!(logs(&mut app).contains(&"5 click".to_owned()));
}

/// 引いている途中で動かせなくしても、ページの途中に残さない。
#[test]
fn disabling_a_drag_settles_on_a_page() {
	let mut app = pages_with(
		"",
		"if (left > 15) v.commit([['prop',1,'scrollEnabled',false]]);",
	);

	drag(&mut app, [90.0, 50.0], [60.0, 50.0], 100.0);
	touch(&mut app, 1, PointerPhase::Up, 60.0, 50.0);
	run(&mut app, 100);
	assert_eq!(page(&mut app), Some(0));
}

/// 画面を回して枠の幅が変わっても、同じページを見せる。
#[test]
fn rotation_keeps_the_page() {
	let mut app = pages(",['command',1,'scrollTo',200,null,false]");

	assert_eq!(page(&mut app), Some(2));
	resize(&mut app, 300.0);
	assert_eq!(page(&mut app), Some(2));
	resize(&mut app, 200.0);
	assert_eq!(page(&mut app), Some(2));
}

/// 別の一覧への `scrollTo` は、めくれている途中のページを止めない。
#[test]
fn commands_for_another_list_do_not_stop_the_page() {
	let mut app = pages_with(
		"",
		"if (left > 50 && !v.told) { v.told = true; \
		v.commit([['command',2,'scrollTo',null,50,true]]); }",
	);

	drag(&mut app, [90.0, 50.0], [60.0, 50.0], 0.0);
	touch(&mut app, 1, PointerPhase::Up, 60.0, 50.0);
	run(&mut app, 100);
	assert_eq!(page(&mut app), Some(1));
}

/// 矢印キーでも、ページの途中では止まらない。
#[test]
fn keys_turn_whole_pages() {
	let mut app = pages("");

	// 動かす要素を、マウスの位置から探させる。
	app.engine.handle(Event::Pointer(PointerEvent {
		id: 9,
		phase: PointerPhase::Move,
		kind: PointerKind::Mouse,
		button: Default::default(),
		x: 50.0,
		y: 50.0,
		modifiers: Default::default(),
		pen: Default::default(),
	}));
	app.engine.handle(Event::Key(KeyEvent {
		down: true,
		key: "ArrowRight".into(),
		code: "ArrowRight".into(),
		repeat: false,
		modifiers: Default::default(),
	}));
	run(&mut app, 100);
	assert_eq!(page(&mut app), Some(1));
}

/// 指が 2 本でも、一覧は指の 2 倍動かず、1 本を離しても残りの指の下で流れない。
#[test]
fn two_fingers_drag_together() {
	let mut app = pages("");
	let top = |app: &mut App| {
		app.engine.frame();
		app.boxes()[0][1]
	};

	touch(&mut app, 1, PointerPhase::Down, 30.0, 95.0);
	touch(&mut app, 2, PointerPhase::Down, 60.0, 95.0);

	for y in [85.0, 75.0, 65.0, 55.0] {
		app.advance(16.0);
		touch(&mut app, 1, PointerPhase::Move, 30.0, y);
		touch(&mut app, 2, PointerPhase::Move, 60.0, y);
	}

	assert!((top(&mut app) + 40.0).abs() <= 5.0, "{}", top(&mut app));
	touch(&mut app, 1, PointerPhase::Up, 30.0, 55.0);
	run(&mut app, 1);

	let before = top(&mut app);

	run(&mut app, 20);
	assert_eq!(top(&mut app), before, "残りの指が押さえている");
	touch(&mut app, 2, PointerPhase::Up, 60.0, 55.0);
	run(&mut app, 100);

	let seen = logs(&mut app);
	let count = |name: &str| seen.iter().filter(|log| log.contains(name)).count();

	assert_eq!((count("begindrag"), count("enddrag")), (1, 1), "{seen:?}");
}

/// 最初のページを端より先へ引き、そのまま内側へ払っても、ページの途中で止まらない。
#[test]
fn flicking_back_from_a_pull_turns_the_page() {
	let mut app = pages("");

	app.record.borrow_mut().bounces = true;
	drag(&mut app, [10.0, 50.0], [90.0, 50.0], 0.0);
	app.advance(16.0);
	touch(&mut app, 1, PointerPhase::Move, 60.0, 50.0);
	touch(&mut app, 1, PointerPhase::Up, 60.0, 50.0);
	run(&mut app, 200);
	assert_eq!(page(&mut app), Some(1));
}

/// 押したことで中身が入れ替わっても、押している部品には離したこととクリックが届く。
#[test]
fn swapping_the_pressed_content_keeps_the_press() {
	let ops = "['create',1,'button'],['prop',1,'onPressIn',true],['prop',1,'class','big'],\
		['create',2,'view'],['prop',2,'class','big'],['insert',1,2,null],\
		['create',9,'view'],['insert',9,1,null],['root',9]";
	let code = format!(
		"const v = globalThis.__ruvo;\n\
		v.onEvent((id, type) => {{\n\
		if (/press|click/.test(type)) console.log(id + ' ' + type);\n\
		if (type === 'pressin') v.commit([['remove',2],['create',3,'view'],\
		['prop',3,'class','big'],['insert',1,3,null]]);\n\
		}});\n\
		v.commit([{ops}]);"
	);
	let mut app = App::new();

	app.update(
		vec![common::module("src/App.tsx", &code)],
		".big{width:200px;height:80px} button{background:none} button:active{background:red}",
	);
	touch(&mut app, 1, PointerPhase::Down, 20.0, 20.0);
	app.advance(16.0);
	app.engine.frame();
	assert_eq!(app.boxes().len(), 1, "押した見た目のまま");
	touch(&mut app, 1, PointerPhase::Up, 20.0, 20.0);
	app.engine.frame();
	assert_eq!(app.boxes().len(), 0);
	assert_eq!(logs(&mut app), ["2 pressin", "1 pressout", "1 click"]);
}

/// トラックパッドで横に `by` だけ動かし、指を離す。
fn swipe(app: &mut App, by: f32) {
	app.engine.handle(Event::WheelPhase(WheelPhase::Began));

	for _ in 0..4 {
		app.advance(16.0);
		wheel(app, by / 4.0);
	}

	app.engine.handle(Event::WheelPhase(WheelPhase::Released));
}

/// 横へのスクロールを1回送る。
fn wheel(app: &mut App, delta_x: f32) {
	app.engine.handle(Event::Wheel(WheelEvent {
		x: 50.0,
		y: 50.0,
		delta_x,
		delta_y: 0.0,
	}));
}

/// 速さがなく OS が慣性を送らないときも、トラックパッドから指を離せばページの位置まで動く。
#[test]
fn lifting_a_trackpad_without_momentum_settles_on_a_page() {
	let mut app = pages("");

	swipe(&mut app, 60.0);
	assert_eq!(page(&mut app), None);

	let wake = app.record.borrow().wake;
	let wait = wake.expect("慣性が来ないことを確かめる時刻") - app.record.borrow().now;

	assert!(wait <= 200.0);
	app.advance(wait);
	app.engine.handle(Event::Wake);
	run(&mut app, 100);
	assert_eq!(page(&mut app), Some(1));
	assert!(logs(&mut app).contains(&"1 momentumscrollend".to_owned()));
}

/// OS の慣性が続いている間は吸着させず、終わってからページの位置まで動かす。
#[test]
fn trackpad_momentum_settles_when_it_ends() {
	let mut app = pages("");

	swipe(&mut app, 40.0);

	for _ in 0..10 {
		app.advance(50.0);
		wheel(&mut app, 3.0);
		app.engine.handle(Event::Wake);
		app.engine.frame();
		assert_eq!(page(&mut app), None);
	}

	app.engine.handle(Event::WheelPhase(WheelPhase::Ended));
	run(&mut app, 100);
	assert_eq!(page(&mut app), Some(1));
}

/// 配置の通知を受けて頼んだ `scrollTo` は、その画面で行う。次に何か起きるまで残らない。
#[test]
fn commands_from_layout_events_run_at_once() {
	let mut app = pages_with(
		",['prop',1,'onLayout',true]",
		"if (type === 'layout' && payload.width > 100) \
		v.commit([['command',1,'scrollTo',payload.width * 2,null,false]]);",
	);

	resize(&mut app, 300.0);
	assert_eq!(page(&mut app), Some(2));
}
