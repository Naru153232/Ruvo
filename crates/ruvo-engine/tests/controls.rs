//! OS の操作部品を、いつ重ね、いつ Ruvo が描くかを検証する。

mod common;

use common::App;
use ruvo_platform::{
	Command, ControlEvent, ControlKind, Event, KeyEvent, Modifiers, Overlay, OverlayContent, Point,
	PointerButton, PointerEvent, PointerKind, PointerPhase, Viewport,
};

/// 入れたスイッチを1つ置く操作。
const SWITCH: &str = "['create',1,'view'],['root',1],\
	['create',2,'view'],['prop',2,'class','ruvo-switch-mark'],\
	['prop',2,'data-control','{\"kind\":\"switch\",\"value\":1,\"tint\":\"#ff0000\"}'],\
	['insert',1,2,null],\
	['create',3,'view'],['prop',3,'class','ruvo-switch-knob'],['insert',2,3,null]";

/// 塗る命令の数を返す。
fn fills(app: &mut App) -> usize {
	(app.engine.frame().commands.iter())
		.filter(|command| matches!(command, Command::Fill { .. }))
		.count()
}

/// 最後にホストへ渡した、最初の表示。
fn first(app: &App) -> Overlay {
	app.record.borrow().overlays[0].clone()
}

/// 重ねた部品の中身は描かず、値と色をホストに渡す。
#[test]
fn a_control_replaces_the_drawn_part() {
	let mut app = App::with_ops(SWITCH, "");

	assert_eq!(fills(&mut app), 0);

	let overlay = first(&app);
	let OverlayContent::Control(control) = overlay.content else {
		panic!("操作部品ではない");
	};

	assert!(overlay.visible && control.is_on());
	assert_eq!(control.kind, ControlKind::Switch);
	assert_eq!(control.tint.map(|color| color.r), Some(1.0));
	assert_eq!(control.track, None);
}

/// ガラス風の下タブは押している間だけ絵柄を入れ替え、取り消すと通常の絵柄に戻す。
#[test]
fn bottom_tab_previews_the_active_icon_until_cancel() {
	let ops = r#"
		['create',1,'view'],['root',1],['create',2,'button'],
		['prop',2,'class','ruvo-bottom-tab ruvo-bottom-previewable'],['insert',1,2,null],
		['create',3,'view'],['prop',3,'class','ruvo-bottom-indicator'],['insert',2,3,null],
		['create',4,'view'],['prop',4,'class','ruvo-bottom-resting'],['insert',3,4,null],
		['text',5,'A'],['insert',4,5,null],
		['create',6,'view'],['prop',6,'class','ruvo-bottom-preview'],['insert',3,6,null],
		['text',7,'B'],['insert',6,7,null]
	"#;
	let mut app = App::with_ops(ops, "button{flex:none;width:100px;height:50px}");

	assert_eq!(app.texts(), ["A"]);
	app.pointer(PointerKind::Touch, PointerPhase::Down, 50.0, 25.0);
	assert_eq!(app.texts(), ["B"]);
	app.pointer(PointerKind::Touch, PointerPhase::Cancel, 50.0, 25.0);
	assert_eq!(app.texts(), ["A"]);
}

/// OS のボタンを使わないときも、フォーカスと押下の面はボタンの角に沿う。
#[test]
fn system_button_focus_and_press_follow_its_shape() {
	for (variant, custom, radius) in [
		("plain", "", 18.0),
		("bordered ruvo-system-destructive", "", 18.0),
		("prominent", "", 18.0),
		("bordered", "border-radius:6px", 6.0),
	] {
		let ops = format!(
			"['create',1,'view'],['root',1],['create',2,'button'],\
			['prop',2,'class','ruvo-system-button ruvo-system-{variant}'],['insert',1,2,null]"
		);
		let css = format!(
			"button{{box-sizing:border-box;width:100px;height:36px;margin:8px;{custom}}}\
			button:active{{background:red}}"
		);
		let mut app = App::with_ops(&ops, &css);

		assert!(app.key("Tab"));

		let commands = &app.engine.frame().commands;
		let ring = commands.iter().find_map(|command| match command {
			Command::Ring { outer, inner, .. } => Some((outer, inner)),
			_ => None,
		});
		let (outer, inner) = ring.expect("選んだボタンに輪郭がない");

		assert_eq!(inner.rect.height, 40.0);
		assert_eq!(inner.radii.map(|corner| corner.width), [radius + 2.0; 4]);
		assert_eq!(outer.radii.map(|corner| corner.height), [radius + 4.0; 4]);
		app.pointer(PointerKind::Mouse, PointerPhase::Down, 32.0, 24.0);

		let commands = &app.engine.frame().commands;

		assert!(!commands.iter().any(|c| matches!(c, Command::Ring { .. })));
		assert!(commands.iter().any(|c| matches!(
			c, Command::Fill { shape, .. } if shape.radii.iter().all(|corner| corner.width == radius)
		)));
	}
}

/// 変形したつまみや、位置を指定したつまみも、重ねた部品の中身として扱い、描かない。
#[test]
fn moved_parts_stay_inside_the_control() {
	for css in [".ruvo-knob{scale:0.5", ".ruvo-knob{position:absolute"] {
		let ops = SWITCH.replace("ruvo-switch-knob", "ruvo-knob");
		let css = format!("{css};width:9px;height:9px;background:red}}");
		let mut app = App::with_ops(&ops, &css);

		assert_eq!(fills(&mut app), 0, "{css}");
		app.engine.frame();
		assert!(first(&app).visible, "{css}");
	}
}

/// 後から描いたものか固定の要素が重なる間は、OS の部品を隠して Ruvo が描く。
#[test]
fn a_covered_control_is_drawn_by_the_engine() {
	let cover = |class: &str| {
		format!("{SWITCH},['create',4,'view'],['prop',4,'class','{class}'],['insert',1,4,null]")
	};
	let css = ".over{position:absolute;left:0;top:0;width:400px;height:400px;background:#0008}\
		.fixed{position:fixed;left:0;top:0;width:400px;height:400px}\
		.away{position:absolute;left:200px;top:200px;width:9px;height:9px;background:red}";

	for (class, visible) in [("over", false), ("fixed", false), ("away", true)] {
		let mut app = App::with_ops(&cover(class), css);

		app.engine.frame();
		assert_eq!(first(&app).visible, visible, "{class}");
	}
}

/// アプリの CSS で部品の色や形を指定しても、OS の部品のままにする。
#[test]
fn app_css_keeps_the_os_control() {
	let mut app = App::with_ops(SWITCH, ".ruvo-switch-mark{background-color:red}");

	assert_eq!(fills(&mut app), 0);
	assert!(first(&app).visible);
}

/// 傾けた部品は Ruvo が描く。薄くした部品は薄さを渡す。
#[test]
fn tilted_controls_are_drawn_by_the_engine() {
	for css in ["view{rotate:10deg}", "view{filter:blur(2px)}"] {
		let mut app = App::with_ops(SWITCH, css);

		assert!(fills(&mut app) > 0, "{css}");
		assert!(app.record.borrow().overlays.is_empty(), "{css}");
	}

	let app = App::with_ops(SWITCH, ":root{opacity:0.5}");
	let OverlayContent::Control(control) = first(&app).content else {
		panic!("操作部品ではない");
	};

	assert_eq!(control.opacity, 0.5);
}

/// 操作の後は、アプリが値を変えなくても、ホストに今の値を渡し直す。
#[test]
fn a_rejected_change_is_sent_back() {
	let mut app = App::with_ops(SWITCH, "");

	app.engine.frame();

	let before = app.record.borrow().overlay_updates;

	app.engine.frame();
	assert_eq!(app.record.borrow().overlay_updates, before);
	app.engine.control_event(2, ControlEvent::Change(0.0));
	app.engine.frame();
	assert_eq!(app.record.borrow().overlay_updates, before + 1);
}

/// 日付や入力欄の部品には、文字の値と見せ方を渡す。
#[test]
fn a_text_control_carries_its_text() {
	let ops = SWITCH.replace(
		"{\"kind\":\"switch\",\"value\":1,\"tint\":\"#ff0000\"}",
		"{\"kind\":\"date\",\"variant\":\"graphical\",\"text\":\"2026-12-27\",\"min\":\"2026-01-01\"}",
	);
	let app = App::with_ops(&ops, "");
	let OverlayContent::Control(control) = first(&app).content else {
		panic!("操作部品ではない");
	};

	assert_eq!(control.kind, ControlKind::Date);
	assert_eq!(control.variant, "graphical");
	assert_eq!(control.text, "2026-12-27");
	assert_eq!(
		(control.min.as_str(), control.max.as_str()),
		("2026-01-01", "")
	);
	assert_eq!(control.step, 1);
}

/// 欄、OS の検索欄、続きの順に並び、画面より縦に長い操作。
const SEARCH: &str = "['create',1,'view'],['root',1],\
	['create',2,'input'],['insert',1,2,null],\
	['create',3,'view'],['prop',3,'class','search'],\
	['prop',3,'data-control','{\"kind\":\"search\",\"text\":\"\"}'],['insert',1,3,null],\
	['create',4,'view'],['prop',4,'class','rest'],['insert',1,4,null]";
const SEARCH_CSS: &str =
	"view,input{flex-shrink:0}input{height:200px}.search{height:40px}.rest{height:600px}";

/// 高さ300の画面の下側を、`height` のキーボードが覆ったことにする。
fn cover_with_keyboard(app: &mut App, height: f32) {
	let mut viewport = Viewport::new(400.0, 300.0, 1.0);

	viewport.keyboard_height = height;
	app.engine.handle(Event::Viewport(viewport));
	app.engine.frame();
}

/// OS の検索欄の、画面での上端を返す。
fn search_top(app: &App) -> f32 {
	first(app).frame.y
}

/// OS の部品が編集を始めたら、Ruvo の欄は入力先でなくなり、ホストにも終わりを伝える。
#[test]
fn a_typing_control_takes_focus_from_an_input() {
	let mut app = App::with_ops(SEARCH, SEARCH_CSS);

	app.click(10.0, 10.0);
	app.engine.frame();
	assert_eq!(app.engine.focused_input(), Some(2));
	assert!(app.record.borrow().text_input.is_some());

	app.engine.control_focus(3, true);
	assert_eq!(app.engine.focused_input(), None);
	assert!(app.record.borrow().text_input.is_none());
}

/// 編集中の OS の部品は、後から出たキーボードにも、先に出ていたキーボードにも隠れない。
#[test]
fn a_typing_control_stays_above_the_keyboard() {
	let mut later = App::with_ops(SEARCH, SEARCH_CSS);

	cover_with_keyboard(&mut later, 0.0);
	assert_eq!(search_top(&later), 200.0);
	later.engine.control_focus(3, true);
	later.engine.frame();
	assert_eq!(search_top(&later), 200.0);
	cover_with_keyboard(&mut later, 150.0);
	assert_eq!(search_top(&later), 110.0);

	let mut before = App::with_ops(SEARCH, SEARCH_CSS);

	cover_with_keyboard(&mut before, 150.0);
	assert_eq!(search_top(&before), 200.0);
	before.engine.control_focus(3, true);
	before.engine.frame();
	assert_eq!(search_top(&before), 110.0);
}

/// 入力欄、中に欄を持つ OS の部品、入力欄2つを順に置く操作。
const FIELDS: &str = "['create',1,'view'],['root',1],['create',2,'input'],['insert',1,2,null],\
	['create',3,'view'],['prop',3,'data-control','{\"kind\":\"combo\",\"text\":\"\"}'],\
	['insert',1,3,null],['create',4,'input'],['insert',3,4,null],\
	['create',5,'input'],['insert',1,5,null],['create',6,'input'],['insert',1,6,null]";

/// OS の部品の編集を終えたところまで進める。
fn left_control() -> App {
	let mut app = App::with_ops(FIELDS, "input,view{height:40px;flex-shrink:0}");

	app.engine.frame();
	app.engine.control_focus(3, true);
	app.engine.control_focus(3, false);
	app
}

/// Tab を押し、フォーカスのある入力欄を返す。
fn tab(app: &mut App, shift: bool) -> Option<u64> {
	app.engine.handle(Event::Key(KeyEvent {
		down: true,
		key: "Tab".into(),
		code: "Tab".into(),
		repeat: false,
		modifiers: Modifiers {
			shift,
			..Modifiers::default()
		},
	}));
	app.engine.focused_input()
}

/// OS の部品から出た後の Tab は、部品の中を飛ばして次の要素へ、Shift と一緒なら前の要素へ移る。
#[test]
fn tab_continues_from_the_left_control() {
	let mut forward = left_control();

	assert_eq!(tab(&mut forward, false), Some(5));
	assert_eq!(tab(&mut forward, false), Some(6));
	assert_eq!(tab(&mut forward, false), Some(2));

	let mut backward = left_control();

	assert_eq!(tab(&mut backward, true), Some(2));
	assert_eq!(tab(&mut backward, true), Some(6));

	// 何もない所を押した後は、最初から始める。
	let mut pressed = left_control();

	pressed.click(10.0, 290.0);
	assert_eq!(tab(&mut pressed, false), Some(2));
}

/// 編集を終えた部品と、フォーカスが Ruvo の要素に移った後の部品は、見せる対象から外す。
#[test]
fn an_idle_control_is_not_revealed() {
	let mut ended = App::with_ops(SEARCH, SEARCH_CSS);

	ended.engine.control_focus(3, true);
	// ほかの部品の終わりは、この部品に影響しない。
	ended.engine.control_focus(4, false);
	ended.engine.control_focus(3, false);
	cover_with_keyboard(&mut ended, 150.0);
	assert_eq!(search_top(&ended), 200.0);

	let mut moved = App::with_ops(SEARCH, SEARCH_CSS);

	moved.engine.control_focus(3, true);
	moved.click(10.0, 10.0);
	cover_with_keyboard(&mut moved, 150.0);
	assert_eq!(moved.engine.focused_input(), Some(2));
	assert_eq!(search_top(&moved), 200.0);
}

/// 操作部品ではない要素の番号や、ない番号を受け取っても、見せる位置を変えない。
#[test]
fn an_unknown_control_is_not_revealed() {
	for id in [4, 99] {
		let mut app = App::with_ops(SEARCH, SEARCH_CSS);

		app.engine.control_focus(id, true);
		cover_with_keyboard(&mut app, 150.0);
		assert_eq!(search_top(&app), 200.0, "{id}");
	}
}

/// つかんでいる途中で使えなくなっても、始めた操作の終わりはアプリに届く。値の変化は届かない。
#[test]
fn a_disabled_control_still_ends() {
	let code = format!(
		"const v = globalThis.__ruvo;\n\
		v.onEvent((id, type, payload) => {{\n\
		if (type !== 'control') return;\n\
		console.log(payload.phase);\n\
		if (payload.phase === 'start') v.commit([['prop',2,'data-control',\
		'{{\"kind\":\"switch\",\"value\":1,\"disabled\":true}}']]);\n\
		}});\n\
		v.commit([{SWITCH}]);"
	);
	let mut app = App::new();

	app.update(vec![common::module("src/App.tsx", &code)], "");
	app.engine.frame();

	for event in [
		ControlEvent::Start,
		ControlEvent::Change(0.5),
		ControlEvent::End,
	] {
		app.engine.control_event(2, event);
		app.engine.frame();
	}

	assert_eq!(app.record.borrow().logs, ["start", "end"]);
}

/// OS の部品の上から始めた指は、部品が使わない向きのときだけ、後ろの一覧を動かす。押す操作には
/// しない。
#[test]
fn drags_over_a_control_scroll_the_list() {
	let point = |x, y| Point { x, y };
	let start = point(20.0, 60.0);

	for (kind, variant, vertical) in [
		("switch", "", true),
		("slider", "", true),
		("slider", "vertical", false),
		("button", "", true),
		("wheel", "", false),
	] {
		let code = format!(
			"const v = globalThis.__ruvo;
			v.onEvent((id, type) => {{ console.log(`${{id}} ${{type}}`); }});
			v.commit([['create',1,'view'],['prop',1,'class','list'],['root',1],
			['create',2,'button'],['prop',2,'class','row'],['insert',1,2,null],
			['create',3,'view'],['prop',3,'class','part'],['insert',2,3,null],
			['prop',3,'data-control','{{\"kind\":\"{kind}\",\"variant\":\"{variant}\",\"value\":1}}']]);"
		);
		let css = ".list{height:100px;overflow:auto} .row{height:900px;flex-shrink:0;\
			align-items:flex-start;justify-content:flex-start;padding:0;border:none}\
			.part{width:80px;height:80px}";
		let mut app = App::new();

		app.update(vec![common::module("src/App.tsx", &code)], css);
		app.engine.frame();
		assert_eq!(app.record.borrow().overlays.len(), 1, "{kind}");
		assert!(
			!app.engine.control_yields(start, point(20.0, 55.0)),
			"{kind}"
		);
		assert!(
			!app.engine.control_yields(start, point(60.0, 60.0)),
			"{kind}"
		);
		assert_eq!(
			app.engine.control_yields(start, point(20.0, 30.0)),
			vertical,
			"{kind} {variant}"
		);

		if !vertical {
			continue;
		}

		app.record.borrow_mut().logs.clear();
		app.engine.take_control_press(PointerEvent {
			id: 1,
			kind: PointerKind::Touch,
			phase: PointerPhase::Down,
			x: start.x,
			y: start.y,
			button: PointerButton::Primary,
			modifiers: Modifiers::default(),
			pen: Default::default(),
		});
		app.pointer(PointerKind::Touch, PointerPhase::Move, 20.0, 30.0);
		app.pointer(PointerKind::Touch, PointerPhase::Up, 20.0, 30.0);

		let logs = app.record.borrow().logs.clone();

		assert!(logs.contains(&"1 scroll".to_owned()), "{kind}: {logs:?}");
		assert!(!logs.iter().any(|line| line.ends_with("click")), "{logs:?}");
	}
}

/// 暦と輪は左端からの戻る操作を除き、指を置いたときから OS だけが動きを見る。
#[test]
fn calendars_and_wheels_skip_the_parent_drag_recognizer() {
	for kind in [
		ControlKind::Wheel,
		ControlKind::Date,
		ControlKind::Time,
		ControlKind::DateTime,
		ControlKind::Days,
	] {
		assert!(!ruvo_engine::watch_control_drag(kind, 25.0), "{kind:?}");
		assert!(ruvo_engine::watch_control_drag(kind, 24.0), "{kind:?}");
	}

	for kind in [
		ControlKind::Slider,
		ControlKind::Switch,
		ControlKind::Button,
	] {
		assert!(ruvo_engine::watch_control_drag(kind, 130.0), "{kind:?}");
	}
}

/// SDK が指で戻す画面では、左の端から内側へ引いた指を、横に動く部品より戻る操作に使う。
#[test]
fn edge_drags_over_a_control_go_back() {
	let point = |x| Point { x, y: 20.0 };

	for (back, yields) in [("drag", true), ("true", false)] {
		let code = format!(
			"const v = globalThis.__ruvo;
			v.onEvent(() => {{}});
			v.commit([['create',1,'view'],['prop',1,'class','screen'],['prop',1,'ruvoBack','{back}'],
			['prop',1,'onMoveShouldSetResponder',true],['root',1],
			['create',2,'view'],['prop',2,'class','part'],['insert',1,2,null],
			['prop',2,'data-control','{{\"kind\":\"slider\",\"value\":1}}']]);"
		);
		let mut app = App::new();

		app.update(
			vec![common::module("src/App.tsx", &code)],
			".screen{height:100px} .part{width:80px;height:40px}",
		);
		app.engine.frame();
		assert_eq!(app.engine.control_yields(point(12.0), point(40.0)), yields);
		assert!(!app.engine.control_yields(point(30.0), point(60.0)));
		assert!(!app.engine.control_yields(point(20.0), point(5.0)));
	}
}

/// 3 倍画面で、スクロールバーを表示する親の中に輪や暦を置く。
fn scrolling_picker(kind: &str, cover: bool) -> App {
	let mut ops = "['create',1,'view'],['root',1],['prop',1,'class','page'],\
		['create',2,'view'],['insert',1,2,null],['prop',2,'class','before'],\
		['create',3,'view'],['insert',1,3,null],['prop',3,'class','picker'],\
		['prop',3,'data-control','{\"kind\":\"wheel\",\"value\":1,\"items\":[\"A\",\"B\"]}'],\
		['create',4,'view'],['insert',3,4,null],['prop',4,'class','inside'],\
		['create',5,'view'],['insert',1,5,null],['prop',5,'class','after']"
		.replace("wheel", kind);
	let css = ".page{overflow:auto}.page>view{flex-shrink:0}.before{height:175px}
		.picker{height:216px}.inside{height:216px;background:red}.after{height:800px}
		.cover{position:absolute;top:190px;right:2px;width:4px;height:70px;background:blue}";

	if cover {
		ops.push_str(",['create',6,'view'],['prop',6,'class','cover'],['insert',1,6,null]");
	}

	let mut app = App::with_ops(&ops, css);

	app.record.borrow_mut().bars = true;
	app.engine
		.handle(Event::Viewport(Viewport::new(400.0, 300.0, 3.0)));
	app.engine.enable_scroll_layer();
	app.engine.frame();
	app
}

/// 幅いっぱいの輪や暦を含むページで、つまみと行き違う間も OS の表示とスクロールバーを保つ。
#[test]
fn picker_stays_native_while_page_scrolls() {
	for kind in ["wheel", "date", "time", "datetime", "days"] {
		let mut app = scrolling_picker(kind, false);
		let initial = first(&app);

		assert!(initial.visible);

		for delta_y in [5.3, -5.3] {
			for _ in 0..63 {
				assert!(app.engine.handle(Event::Wheel(ruvo_platform::WheelEvent {
					x: 10.0,
					y: 10.0,
					delta_x: 0.0,
					delta_y,
				})));
				app.advance(16.0);

				// つまみだけを塗る。代替表示の赤い枠は描かない。
				assert_eq!(fills(&mut app), 1, "{kind}");
				let next = first(&app);

				assert!(next.visible, "{kind}: {:?}", next.frame);
				assert_eq!(next.content, initial.content);
			}
		}

		assert_eq!(first(&app).frame, initial.frame);
	}
}

/// アプリ自身の幅 4px の表示はスクロールバーと同じ形でも手前に描く。
#[test]
fn app_content_still_covers_a_picker() {
	let app = scrolling_picker("wheel", true);

	assert!(!first(&app).visible);
}

/// OS に載せる面では、操作部品と違って面の中も描く。子で面の印は隠れない。
#[test]
fn presentation_reports_panel_and_keeps_painting_children() {
	let mut app = App::with_ops(
		r#"['create',1,'view'],['root',1],
		['create',2,'view'],['prop',2,'style','width:280px;height:220px;overflow:auto'],
		['prop',2,'data-control','{"kind":"sheet","variant":"dialog","text":"0"}'],
		['insert',1,2,null],
		['create',3,'view'],['prop',3,'style','width:60px;height:180px;background-color:red'],
		['insert',2,3,null]"#,
		"",
	);

	assert_eq!(fills(&mut app), 1);
	let overlay = first(&app);
	assert!(overlay.visible);
	assert_eq!(overlay.frame.width, 280.0);
	assert_eq!(overlay.frame.height, 220.0);
	let OverlayContent::Control(control) = overlay.content else {
		panic!("画面の印ではない");
	};
	assert_eq!(control.kind, ControlKind::Sheet);
	assert_eq!(control.variant, "dialog");
}
