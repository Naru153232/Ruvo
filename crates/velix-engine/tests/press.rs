//! 押す操作をクリック、長押し、スクロールの停止のどれにするかの検査。

mod common;

use common::App;
use velix_platform::{PointerKind, PointerPhase};

/// 高さ 40 のボタンを1つ置き、`response` に書いた反応を返す画面を作る。
fn button(response: &str) -> App {
	let mut app = App::new();
	let code = format!(
		r#"
		const v = globalThis.__velix;
		v.commit([['create',1,'view'],['create',2,'button'],['insert',1,2,null],['root',1]]);
		v.onEvent((id, type) => {{
			if (/^(click|longpress|contextmenu)$/.test(type)) console.log(type);
			return ({response})[type];
		}});
	"#
	);

	app.update(
		vec![common::module("src/App.tsx", &code)],
		"button{height:40px}",
	);
	app
}

/// 1 秒押してから離し、届いたイベントを返す。
fn hold(kind: PointerKind, response: &str) -> Vec<String> {
	let mut app = button(response);

	app.pointer(kind, PointerPhase::Down, 5.0, 5.0);
	app.advance(1000.0);
	app.pointer(kind, PointerPhase::Up, 5.0, 5.0);

	app.record.borrow().logs.clone()
}

/// 長押しを使うハンドラーがなければ、ゆっくり押しても離したときにクリックになる。
#[test]
fn slow_presses_click_when_the_long_press_is_unused() {
	assert_eq!(hold(PointerKind::Mouse, "{}"), ["longpress", "click"]);
	assert_eq!(
		hold(PointerKind::Touch, "{}"),
		["longpress", "contextmenu", "click"]
	);
}

/// 長押しかメニューのハンドラーが動いたら、クリックにしない。
#[test]
fn used_long_presses_do_not_click() {
	assert_eq!(
		hold(PointerKind::Mouse, "{longpress:'heard'}"),
		["longpress"]
	);
	assert_eq!(hold(PointerKind::Touch, "{longpress:true}"), ["longpress"]);

	// 既定の動作を止めていなければ、メニューを開く操作は続けて届く。
	for response in [
		"{longpress:'heard'}",
		"{contextmenu:'heard'}",
		"{contextmenu:true}",
	] {
		assert_eq!(
			hold(PointerKind::Touch, response),
			["longpress", "contextmenu"],
			"{response}"
		);
	}
}

/// 上に固定のボタン、下に長い一覧を置く。一覧の行とボタンのクリックだけを記録する。
fn list() -> App {
	let mut app = App::new();
	let code = r#"
		const v = globalThis.__velix;
		const ops = [['create',1,'view'],['prop',1,'class','page'],['create',2,'button'],
			['create',3,'view'],['prop',3,'class','list'],['insert',1,2,null],['insert',1,3,null]];
		for (let id = 10; id < 200; id++) ops.push(['create',id,'button'],['insert',3,id,null]);
		v.commit([...ops, ['root',1]]);
		v.onEvent((id, type) => {
			if (type === 'click' || type === 'longpress') console.log(id === 2 ? 'bar' : type);
		});
	"#;

	app.update(
		vec![common::module("src/App.tsx", code)],
		".page{height:100%} .list{overflow:auto;flex:1} button{height:40px;flex-shrink:0}",
	);
	app
}

/// 指で `from` から `to` まで払い、離してから少し進める。
fn flick(app: &mut App, from: f32, to: f32) {
	app.pointer(PointerKind::Touch, PointerPhase::Down, 50.0, from);

	for step in 1..=8 {
		let y = from + (to - from) * step as f32 / 8.0;

		app.advance(16.0);
		app.pointer(PointerKind::Touch, PointerPhase::Move, 50.0, y);
	}

	app.pointer(PointerKind::Touch, PointerPhase::Up, 50.0, to);

	for _ in 0..3 {
		app.advance(16.0);
		app.engine.frame();
	}
}

/// `ms` の間触れてから離す。
fn tap(app: &mut App, kind: PointerKind, y: f32, ms: f64) {
	app.pointer(kind, PointerPhase::Down, 50.0, y);
	app.advance(ms);
	app.pointer(kind, PointerPhase::Up, 50.0, y);
}

/// 慣性で動く一覧に触れた指は、止めるだけで行を押さない。止まった後は押せる。
#[test]
fn touching_a_moving_list_only_stops_it() {
	for ms in [50.0, 1000.0] {
		let mut app = list();

		flick(&mut app, 180.0, 60.0);
		tap(&mut app, PointerKind::Touch, 100.0, ms);
		assert!(app.record.borrow().logs.is_empty(), "{ms}");
		tap(&mut app, PointerKind::Touch, 100.0, 50.0);
		assert_eq!(app.record.borrow().logs, ["click"]);
	}
}

/// 端から戻っている途中の一覧も、触れた指では押さない。
#[test]
fn touching_a_returning_list_only_stops_it() {
	let mut app = list();

	app.record.borrow_mut().bounces = true;
	flick(&mut app, 60.0, 180.0);
	tap(&mut app, PointerKind::Touch, 100.0, 50.0);
	assert!(app.record.borrow().logs.is_empty());

	// 指を離すと戻り終える。
	for _ in 0..100 {
		app.advance(16.0);
		app.engine.frame();
	}

	tap(&mut app, PointerKind::Touch, 100.0, 50.0);
	assert_eq!(app.record.borrow().logs, ["click"]);
}

/// 一覧が動いていても、一覧の外のボタンとマウスのクリックは普段どおり届く。
#[test]
fn presses_outside_a_moving_list_still_click() {
	let mut app = list();

	flick(&mut app, 180.0, 60.0);
	tap(&mut app, PointerKind::Touch, 20.0, 50.0);
	flick(&mut app, 180.0, 60.0);
	tap(&mut app, PointerKind::Mouse, 100.0, 50.0);
	assert_eq!(app.record.borrow().logs, ["bar", "click"]);
}
