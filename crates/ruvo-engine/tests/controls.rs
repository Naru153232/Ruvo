//! OS の操作部品を、いつ重ね、いつ Ruvo が描くかを検証する。

mod common;

use common::App;
use ruvo_platform::{Command, ControlEvent, ControlKind, Overlay, OverlayContent};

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

/// アプリの CSS が見た目を変えた部品と、傾けた部品は Ruvo が描く。薄くした部品は薄さを渡す。
#[test]
fn restyled_controls_are_drawn_by_the_engine() {
	for css in [
		".ruvo-switch-mark{background-color:red}",
		"view{rotate:10deg}",
		"view{filter:blur(2px)}",
	] {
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
