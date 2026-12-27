//! `onLayout`、`hitSlop`、`pointerEvents`、Responder などの、触れる操作の属性の検査。

mod common;

use common::App;
use ruvo_platform::{Event, KeyEvent, PointerButton, PointerEvent, PointerKind, PointerPhase};

/// 届いたイベントを `番号 種類` で記録し、`answer` の式の値を返す画面を作る。
fn app(ops: &str, css: &str, answer: &str) -> App {
	let mut app = App::new();
	let code = format!(
		"const v = globalThis.__ruvo;
		v.commit([{ops}]);
		v.onEvent((id, type, payload) => {{
			console.log(`${{id}} ${{type}}`);
			if (type === 'layout' || type === 'measured') console.log(JSON.stringify(payload));
			return {answer};
		}});
		globalThis.v = v;"
	);

	app.update(vec![common::module("src/App.tsx", &code)], css);
	app.engine.frame();
	app
}

/// これまでの記録を取り出す。
fn logs(app: &mut App) -> Vec<String> {
	std::mem::take(&mut app.record.borrow_mut().logs)
}

/// マウスで `x`、`y` を押して離し、クリックを受けた要素を返す。
fn click(app: &mut App, x: f32, y: f32) -> Option<String> {
	logs(app);
	app.pointer(PointerKind::Mouse, PointerPhase::Down, x, y);
	app.pointer(PointerKind::Mouse, PointerPhase::Up, x, y);

	logs(app)
		.into_iter()
		.find_map(|line| line.strip_suffix(" click").map(str::to_owned))
}

/// 上下に重ねない2つの箱と、その親。
const TWO: &str = "['create',1,'view'],['create',2,'view'],['create',3,'view'],
	['prop',2,'class','box'],['prop',3,'class','box'],
	['insert',1,2,null],['insert',1,3,null],['root',1]";
const BOX: &str = ".box{height:40px;width:100px;margin-bottom:20px}";

/// 最初の配置と、大きさが変わったときだけ届く。
#[test]
fn layout_is_reported_once_per_change() {
	let ops = format!("{TWO},['prop',3,'onLayout',true]");
	let mut app = app(&ops, BOX, "undefined");

	assert_eq!(
		logs(&mut app),
		["3 layout", r#"{"height":40,"width":100,"x":0,"y":60}"#]
	);
	app.engine.frame();
	assert_eq!(logs(&mut app), [""; 0]);
}

/// `hitSlop` は外側でも押せ、後ろに描いた要素の枠より手前の要素を優先する。
#[test]
fn hit_slop_widens_the_target() {
	let ops = format!("{TWO},['prop',2,'hitSlop','0 0 10 5']");
	let mut app = app(&ops, BOX, "undefined");

	assert_eq!(click(&mut app, 50.0, 45.0).as_deref(), Some("2"));
	assert_eq!(click(&mut app, 50.0, 55.0).as_deref(), Some("1"));
}

/// 4つの値が、自分と中の要素のどちらを通すかを決める。
#[test]
fn pointer_events_choose_who_receives() {
	for (value, inside, outside) in [
		("auto", "3", "2"),
		("none", "1", "1"),
		("box-none", "3", "1"),
		("box-only", "2", "2"),
	] {
		let ops = format!(
			"['create',1,'view'],['create',2,'view'],['create',3,'view'],
			['prop',2,'class','outer'],['prop',3,'class','inner'],['prop',2,'pointerEvents','{value}'],
			['insert',1,2,null],['insert',2,3,null],['root',1]"
		);

		// 重ね合わせの段に上がった要素でも、結果は変わらない。
		for position in ["static", "absolute;z-index:3"] {
			let css = format!(
				".outer{{width:100px;height:100px}} .inner{{width:40px;height:40px;position:{position}}}"
			);
			let mut app = app(&ops, &css, "undefined");

			assert_eq!(
				click(&mut app, 10.0, 10.0).as_deref(),
				Some(inside),
				"{value} {position}"
			);
			assert_eq!(
				click(&mut app, 80.0, 80.0).as_deref(),
				Some(outside),
				"{value} {position}"
			);
		}
	}
}

/// 押し始めと終わりが一度ずつ届き、長押しの時間を変えられる。
#[test]
fn presses_report_their_start_and_end() {
	let ops = format!("{TWO},['prop',2,'onPressIn',true],['prop',2,'delayLongPress',100]");
	let mut app = app(&ops, BOX, "type === 'longpress'");

	logs(&mut app);
	app.pointer(PointerKind::Touch, PointerPhase::Down, 5.0, 5.0);
	assert_eq!(logs(&mut app), ["2 pointerdown", "2 pressin"]);
	app.advance(120.0);
	assert_eq!(logs(&mut app), ["2 longpress"]);
	app.pointer(PointerKind::Touch, PointerPhase::Up, 5.0, 5.0);
	assert_eq!(logs(&mut app), ["2 pressout", "2 pointerup"]);
}

/// 出入りした要素だけに届き、中の要素へ移っても外側には届かない。
#[test]
fn hover_reports_only_crossed_elements() {
	let ops = format!(
		"{TWO},['prop',1,'onPointerEnter',true],['prop',2,'onHoverIn',true],['prop',2,'onHoverOut',true]"
	);
	let mut app = app(&ops, BOX, "undefined");
	let mut hover = |y| {
		logs(&mut app);
		app.pointer(PointerKind::Mouse, PointerPhase::Move, 5.0, y);
		logs(&mut app)
			.into_iter()
			.filter(|line| !line.ends_with("move"))
			.collect::<Vec<_>>()
	};

	assert_eq!(hover(5.0), ["1 pointerenter", "2 pointerenter"]);
	assert_eq!(hover(10.0), [""; 0]);
	assert_eq!(hover(65.0), ["2 pointerleave"]);
}

/// 一覧の中で横に動かす要素が受け持つと、スクロールせず、押す操作も取り消す。
#[test]
fn responders_win_over_scrolling() {
	let ops = "['create',1,'view'],['create',2,'view'],['create',3,'button'],
		['prop',1,'class','list'],['prop',2,'class','tall'],['prop',3,'class','row'],
		['prop',2,'onMoveShouldSetResponder',true],
		['insert',1,2,null],['insert',2,3,null],['root',1]";
	let css =
		".list{height:100px;overflow:auto} .tall{height:900px;flex-shrink:0} .row{height:80px}";

	for (answer, scrolls) in [("type === 'pointermove'", false), ("undefined", true)] {
		let mut app = app(ops, css, answer);

		app.pointer(PointerKind::Touch, PointerPhase::Down, 5.0, 60.0);

		for y in [50.0, 30.0, 10.0] {
			app.advance(16.0);
			app.pointer(PointerKind::Touch, PointerPhase::Move, 5.0, y);
		}

		app.pointer(PointerKind::Touch, PointerPhase::Up, 5.0, 10.0);
		let seen = logs(&mut app);

		assert_eq!(
			seen.iter().any(|line| line == "1 scroll"),
			scrolls,
			"{seen:?}"
		);
		assert!(!seen.iter().any(|line| line.ends_with("click")), "{seen:?}");
	}
}

/// 引いている途中で触れた要素が消えても、残る祖先に動きと終わりが届き、クリックにはしない。
#[test]
fn drags_survive_the_removal_of_the_pressed_element() {
	let ops = "['create',1,'view'],['create',2,'view'],['create',3,'view'],['create',4,'view'],
		['prop',2,'class','row'],['prop',4,'class','row'],['prop',2,'onMoveShouldSetResponder',true],
		['insert',1,2,null],['insert',2,3,null],['insert',3,4,null],['root',1]";
	let answer = "(id === 4 && type === 'pointermove' && v.commit([['remove',3]]),
		type === 'pointermove')";

	for (end, last) in [
		(PointerPhase::Up, "2 pointerup"),
		(PointerPhase::Cancel, "2 pointercancel"),
	] {
		let mut app = app(ops, ".row{height:60px}", answer);

		app.pointer(PointerKind::Touch, PointerPhase::Down, 50.0, 30.0);

		for x in [30.0, 20.0] {
			app.pointer(PointerKind::Touch, PointerPhase::Move, x, 30.0);
		}

		app.pointer(PointerKind::Touch, end, 20.0, 30.0);
		assert_eq!(
			logs(&mut app),
			["4 pointerdown", "4 pointermove", "2 pointermove", last]
		);
	}
}

/// 押した見た目で中身を入れ替えても、押したままにならず、クリックになる。
#[test]
fn swapping_the_pressed_content_keeps_the_press() {
	let ops = "['create',1,'view'],['create',2,'view'],['create',3,'view'],
		['prop',2,'class','row'],['prop',3,'class','row'],['prop',2,'onPressIn',true],
		['prop',2,'onPressOut',true],
		['insert',1,2,null],['insert',2,3,null],['root',1]";
	// 消えた中身がそれ自体を押せる要素なら、代わりに祖先を押したことにしない。
	for (extra, clicks) in [("", true), (",['prop',3,'onPressIn',true]", false)] {
		let answer = "void (type === 'pressin' && v.commit([['remove',3],['create',4,'view'],
			['prop',4,'class','row'],['insert',2,4,null]]))";
		let mut app = app(&format!("{ops}{extra}"), ".row{height:60px}", answer);

		app.pointer(PointerKind::Touch, PointerPhase::Down, 50.0, 30.0);
		app.pointer(PointerKind::Touch, PointerPhase::Up, 50.0, 30.0);
		let seen = logs(&mut app);

		assert!(seen.contains(&"2 pressout".to_owned()), "{seen:?}");
		assert_eq!(
			seen.iter().any(|line| line == "2 click"),
			clicks,
			"{seen:?}"
		);
	}
}

/// 指で動かしている途中で取り消されても、一覧は終わりを受け取り、区切りへそろう。
#[test]
fn cancelled_scroll_drags_end_and_snap() {
	let ops = "['create',1,'view'],['create',2,'view'],['prop',1,'class','list'],
		['prop',2,'class','tall'],['prop',1,'snapToInterval',40],['insert',1,2,null],['root',1]";
	let css = ".list{height:100px;overflow:auto} .tall{height:900px;flex-shrink:0}";
	let mut app = app(ops, css, "undefined");

	app.pointer(PointerKind::Touch, PointerPhase::Down, 5.0, 80.0);

	for y in [60.0, 30.0] {
		app.advance(100.0);
		app.pointer(PointerKind::Touch, PointerPhase::Move, 5.0, y);
	}

	logs(&mut app);
	app.pointer(PointerKind::Touch, PointerPhase::Cancel, 5.0, 30.0);
	let seen = logs(&mut app);

	assert!(seen.contains(&"1 scrollenddrag".to_owned()), "{seen:?}");

	for _ in 0..100 {
		app.advance(16.0);
	}

	let seen = logs(&mut app);

	assert!(seen.contains(&"1 scroll".to_owned()), "{seen:?}");
}

/// 一覧を動かしている指が拡大と回転に使われたら、一覧のドラッグはそこで終わる。
#[test]
fn gestures_end_the_scroll_drag_they_take_over() {
	let ops = "['create',1,'view'],['create',2,'view'],['prop',1,'class','list'],
		['prop',2,'class','tall'],['insert',1,2,null],['root',1]";
	let css = ".list{height:100px;overflow:auto} .tall{height:900px;flex-shrink:0}";
	let mut app = app(ops, css, "type === 'gesturestart'");
	let touch = |app: &mut App, id, phase, y| {
		app.engine.handle(Event::Pointer(PointerEvent {
			id,
			phase,
			kind: PointerKind::Touch,
			button: PointerButton::Primary,
			x: 5.0,
			y,
			modifiers: Default::default(),
			pen: Default::default(),
		}));
	};

	touch(&mut app, 1, PointerPhase::Down, 80.0);

	for y in [60.0, 30.0] {
		app.advance(16.0);
		touch(&mut app, 1, PointerPhase::Move, y);
	}

	logs(&mut app);
	touch(&mut app, 2, PointerPhase::Down, 90.0);
	let seen = logs(&mut app);

	assert!(seen.contains(&"1 scrollenddrag".to_owned()), "{seen:?}");
}

/// フォーカスできると指定した要素は、Tab と名前で移れて Enter で押せる。
#[test]
fn focusable_elements_take_keys() {
	let ops = format!(
		"{TWO},['prop',2,'focusable',true],['prop',2,'nextFocusDown','last'],
		['prop',3,'focusable',true],['prop',3,'id','last']"
	);
	let mut app = app(&ops, BOX, "undefined");
	let mut key = |name: &str| {
		logs(&mut app);
		app.engine.handle(Event::Key(KeyEvent {
			down: true,
			key: name.into(),
			code: name.into(),
			repeat: false,
			modifiers: Default::default(),
		}));
		logs(&mut app)
	};

	assert!(key("Tab").contains(&"2 focus".to_owned()));
	assert!(key("ArrowDown").contains(&"3 focus".to_owned()));
	assert!(key("Enter").contains(&"3 click".to_owned()));
}

/// 指が少しずれて離れても、指定した幅の中ならクリックになる。
#[test]
fn retention_keeps_the_press() {
	for (offset, expected) in [("null", "1 click"), ("'20 20 20 20'", "2 click")] {
		let ops = format!("{TWO},['prop',2,'pressRetentionOffset',{offset}]");
		let mut app = app(&ops, BOX, "undefined");

		app.pointer(PointerKind::Mouse, PointerPhase::Down, 5.0, 38.0);
		app.pointer(PointerKind::Mouse, PointerPhase::Up, 5.0, 46.0);
		assert!(logs(&mut app).contains(&expected.to_owned()));
	}
}

/// `ref` の `measure` は、親からの位置と画面での位置を返す。
#[test]
fn measure_answers_with_the_token() {
	let ops = format!("{TWO},['command',3,'measure',7]");
	let mut app = app(&ops, BOX, "undefined");

	assert_eq!(
		logs(&mut app),
		[
			"3 measured",
			r#"{"height":40,"pageX":0,"pageY":60,"token":7,"width":100,"x":0,"y":60}"#
		]
	);
}
