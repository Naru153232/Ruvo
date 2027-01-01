//! 複数の指を離した順序と中断のタイミングによらず、押している要素だけが反応することを調べる。

mod common;

use PointerPhase::{Cancel, Down, Move, Up};
use common::App;
use ruvo_compiler::Compiler;
use ruvo_platform::{
	Event, JsEngine, Lifecycle, PointerEvent, PointerKind, PointerPhase, Viewport,
};

/// 指の番号を指定し、同じ座標でも別の接触として送る。
fn touch<J: JsEngine>(app: &mut App<J>, id: u64, phase: PointerPhase, y: f32) -> bool {
	app.engine.handle(Event::Pointer(PointerEvent {
		id,
		kind: PointerKind::Touch,
		phase,
		x: 20.0,
		y,
		button: Default::default(),
		modifiers: Default::default(),
		pen: Default::default(),
	}))
}

/// 背景を描くのは押している間のボタンとその親だけ。取消と誤発火はログで判別する。
fn buttons() -> App {
	let mut app = App::new();
	let code = r#"
		const v = globalThis.__ruvo;
		v.commit([['create',99,'view'],['create',1,'view'],['prop',1,'class','pair'],
			['create',2,'button'],['create',3,'button'],
			['insert',1,2,null],['insert',1,3,null],['insert',99,1,null],['root',99]]);
		v.onEvent((id, type, data) => {
			if (type === 'pointercancel') console.log([id, data.pointerId, data.pointerType, data.y].join("/"));
			if (type === 'click' || type === 'longpress') console.log(type);
		});
	"#;

	app.update(
		vec![common::module("src/App.tsx", code)],
		"button{height:50px;background:transparent} \
		button:active{background:red} .pair:active{background:blue}",
	);
	app
}

/// 別々のボタンを押し、一方を取り消しても残りと共通の親は押下状態を保つ。
#[test]
fn both_targets_and_parent_stay_active() {
	let mut app = buttons();

	assert!(touch(&mut app, 1, Down, 20.0));
	assert!(touch(&mut app, 2, Down, 70.0));
	assert_eq!(app.boxes().len(), 3);
	assert!(touch(&mut app, 1, Cancel, 20.0));
	let boxes = app.boxes();

	assert_eq!(boxes.len(), 2);
	assert_eq!(boxes[1][1], 50.0);
	assert!(touch(&mut app, 2, Up, 70.0));
	assert!(app.boxes().is_empty());
	assert_eq!(app.record.borrow().logs, ["2/1/touch/20", "click"]);
}

/// 同じボタンは最後の指が離れた時点で押下状態を解く。
#[test]
fn same_target_waits_for_last_touch() {
	let mut app = buttons();

	assert!(app.boxes().is_empty());
	touch(&mut app, 9, Down, 10.0);
	touch(&mut app, 3, Down, 30.0);
	assert_eq!(app.boxes().len(), 2);
	touch(&mut app, 3, Up, 30.0);
	assert_eq!(app.boxes().len(), 2);
	touch(&mut app, 9, Cancel, 10.0);
	assert!(app.boxes().is_empty());
}

/// 同じ要素で長押しが成立した指と直近の座標を一緒に受け取れる。
#[test]
fn long_press_identifies_the_touch_at_its_latest_position() {
	let mut app = App::new();
	let code = r#"
		const v = globalThis.__ruvo;
		v.commit([['create',1,'view'],['root',1]]);
		v.onEvent((id, type, data) => {
			if (type === 'longpress') {
				console.log([data.pointerId, data.x, data.y].join('/'));
				return true;
			}
		});
	"#;

	app.update(
		vec![common::module("src/App.tsx", code)],
		"view{height:100px}",
	);
	touch(&mut app, 9, Down, 10.0);
	touch(&mut app, 3, Down, 30.0);
	touch(&mut app, 9, Move, 12.0);
	touch(&mut app, 3, Up, 30.0);
	app.advance(800.0);
	assert_eq!(app.record.borrow().logs, ["9/20/12"]);
	touch(&mut app, 9, Up, 12.0);
	assert!(app.errors().is_empty());
}

/// OS が終了通知を送らなくても、非アクティブ化の時点で各指を一度だけ取り消す。
#[test]
fn interrupted_touches_never_fire_after_resume() {
	for stop in [
		Event::WindowFocus(false),
		Event::Lifecycle(Lifecycle::Inactive),
		Event::Lifecycle(Lifecycle::Background),
	] {
		let mut app = buttons();

		touch(&mut app, 3, Down, 10.0);
		touch(&mut app, 6, Down, 70.0);
		touch(&mut app, 3, Move, 15.0);
		app.engine.handle(stop);
		assert_eq!(app.record.borrow().logs.len(), 2);
		app.engine.handle(Event::Lifecycle(Lifecycle::Background));
		app.advance(800.0);
		app.engine.handle(Event::Lifecycle(Lifecycle::Active));
		app.engine.handle(Event::WindowFocus(true));
		assert!(!touch(&mut app, 3, Cancel, 15.0));
		assert!(!touch(&mut app, 6, Up, 70.0));
		assert!(app.boxes().is_empty());
		assert_eq!(app.record.borrow().logs, ["2/3/touch/15", "3/6/touch/70"]);
		assert!(app.errors().is_empty());
	}
}

/// 同じ番号で再度押し始めた場合は、前の要素に取り消しを送り、直前の位置を伝える。
#[test]
fn reused_pointer_id_cancels_before_new_press() {
	let mut app = buttons();

	touch(&mut app, 11, Down, 10.0);
	touch(&mut app, 11, Move, 18.0);
	touch(&mut app, 11, Down, 70.0);
	assert_eq!(app.record.borrow().logs, ["2/11/touch/18"]);
	let boxes = app.boxes();

	assert_eq!(boxes.len(), 2);
	assert_eq!(boxes[1][1], 50.0);
	touch(&mut app, 11, Up, 70.0);
	assert!(app.boxes().is_empty());
	assert_eq!(app.record.borrow().logs, ["2/11/touch/18", "click"]);
}

/// 2本目だけが拡大と回転の開始を試み、操作に使う指の取り消しは番号順に届く。
#[test]
fn two_fingers_are_claimed_in_pointer_order() {
	for claim in [true, false] {
		let mut app = App::new();
		let code = format!(
			"const v = globalThis.__ruvo;
			v.commit([['create',1,'view'],['root',1]]);
			v.onEvent((id, type, data) => {{
				if (type === 'pointercancel') console.log(String(data.pointerId));
				if (type === 'gesturestart') {{ console.log(type); return {claim}; }}
			}});"
		);

		app.update(
			vec![common::module("src/App.tsx", &code)],
			"view{height:100px}",
		);
		touch(&mut app, 9, Down, 10.0);
		assert!(app.record.borrow().logs.is_empty());
		touch(&mut app, 3, Down, 30.0);
		touch(&mut app, 5, Down, 50.0);
		if claim {
			assert_eq!(app.record.borrow().logs, ["gesturestart", "3", "9"]);
		} else {
			assert_eq!(app.record.borrow().logs, ["gesturestart"]);
			app.engine.handle(Event::WindowFocus(false));
			assert_eq!(app.record.borrow().logs, ["gesturestart", "3", "5", "9"]);
		}
	}
}

/// 同じ描画周期に別のボタンの当たり判定を行っても、押下の背景を描き忘れない。
#[test]
fn pending_style_survives_second_hit_test() {
	let mut app = buttons();

	assert!(app.boxes().is_empty());
	touch(&mut app, 5, Down, 25.0);
	assert!(!touch(&mut app, 8, Down, -100.0));
	assert_eq!(app.boxes().len(), 2);
	touch(&mut app, 5, Cancel, 25.0);
	assert!(app.boxes().is_empty());
}

/// スクロールへの移行で一度取り消した指は、画面を離れるときに再度通知しない。
#[test]
fn scroll_cancels_only_the_dragged_touch_once() {
	let mut app = App::new();
	let code = r#"
		const v = globalThis.__ruvo;
		v.commit([['create',1,'view'],['create',2,'button'],['create',3,'button'],
			['create',4,'view'],['insert',1,2,null],['insert',1,3,null],['insert',1,4,null],['root',1]]);
		v.onEvent((id, type, data) => {
			if (type === 'pointercancel') console.log(String(data.pointerId));
		});
	"#;

	app.update(
		vec![common::module("src/App.tsx", code)],
		"button{height:50px;flex-shrink:0;background:transparent} \
		button:active{background:red} view > view{height:500px;flex-shrink:0}",
	);
	touch(&mut app, 2, Down, 80.0);
	touch(&mut app, 1, Down, 30.0);
	touch(&mut app, 2, Move, 65.0);
	assert_eq!(app.record.borrow().logs, ["2"]);
	assert_eq!(app.boxes().len(), 1);
	app.engine.handle(Event::Lifecycle(Lifecycle::Inactive));
	assert_eq!(app.record.borrow().logs, ["2", "1"]);
	assert!(app.boxes().is_empty());
}

/// 実際のサンプルを変換し、移動、取り消し、表示上の座標とピークの記録を調べる。
fn constellation<J: JsEngine>(js: J) {
	let folder = tempfile::tempdir().unwrap();
	let source = include_str!("../../../examples/touch/src/App.tsx");
	let css = include_str!("../../../examples/touch/src/App.css");

	std::fs::write(folder.path().join("App.tsx"), source).unwrap();
	std::fs::write(folder.path().join("App.css"), css).unwrap();
	let update = Compiler::new(folder.path(), "App.tsx").build_all().unwrap();
	let mut app = App::from_js(js);

	app.engine
		.handle(Event::Viewport(Viewport::new(390.0, 844.0, 3.0)));
	app.engine.apply_update(update.into_update(1));
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	assert!(app.texts().contains(&"最大 0 点".to_owned()));
	touch(&mut app, 8, Down, 240.0);
	touch(&mut app, 2, Down, 360.0);
	touch(&mut app, 8, Move, 300.0);
	assert!(app.texts().contains(&"接触中 2 点".to_owned()));
	let stars = app.boxes();

	assert!(stars.contains(&[-4.0, 276.0, 48.0, 48.0]), "{stars:?}");
	assert!(stars.contains(&[-4.0, 336.0, 48.0, 48.0]));
	touch(&mut app, 8, Up, 300.0);
	assert!(app.texts().contains(&"接触中 1 点".to_owned()));
	assert!(!app.boxes().contains(&[-4.0, 276.0, 48.0, 48.0]));
	app.engine.handle(Event::WindowFocus(false));
	app.engine.handle(Event::WindowFocus(true));
	assert!(app.texts().contains(&"接触中 0 点".to_owned()));
	assert!(app.texts().contains(&"最大 2 点".to_owned()));
	let reset = app
		.engine
		.semantics()
		.into_iter()
		.find(|n| n.label == "リセット")
		.unwrap();

	assert!(app.engine.accessibility_activate(reset.id));
	assert!(app.texts().contains(&"最大 0 点".to_owned()));
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	assert!(
		app.record.borrow().logs.is_empty(),
		"{:?}",
		app.record.borrow().logs
	);
}

/// Android と画面なしホストが使う QuickJS で検査する。
#[test]
fn constellation_quickjs() {
	constellation(ruvo_js_quickjs::QuickJsEngine::new().unwrap());
}

/// Apple の JavaScriptCore でも同じ配置と同時操作を検査する。
#[cfg(target_vendor = "apple")]
#[test]
fn constellation_javascriptcore() {
	constellation(ruvo_js_jsc::JscEngine::new().unwrap());
}
