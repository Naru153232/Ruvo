//! スクロール、フォーカス、文字の編集を確認する。

mod common;

use std::ops::Range;

use common::App;
use ruvo_engine::{EditCommand, Motion, TextInputState};
use ruvo_platform::{Event, PointerKind, PointerPhase, TextInputKind, WheelEvent};

/// 高さ100の一覧の中に、高さ50の項目が10個ある画面を作る。
fn list() -> App {
	let mut ops = String::from("['create',1,'view'],['prop',1,'class','list'],['root',99]");

	ops.insert_str(0, "['create',99,'view'],");
	ops += ",['insert',99,1,null]";

	for id in 2..12 {
		ops += &format!(",['create',{id},'button'],['insert',1,{id},null]");
	}

	App::with_ops(
		&ops,
		".list{height:100px;overflow:auto} button{height:50px;flex-shrink:0;background:red}",
	)
}

/// ホイールで動き、端で止まることを確認する。
#[test]
fn wheel_scrolls_within_the_range() {
	let mut app = list();
	let wheel = |app: &mut App, delta_y| {
		app.engine.handle(Event::Wheel(WheelEvent {
			x: 10.0,
			y: 10.0,
			delta_x: 0.0,
			delta_y,
		}))
	};

	assert!(wheel(&mut app, 30.0));
	assert_eq!(app.boxes()[0][1], -30.0);
	assert!(wheel(&mut app, 9999.0));
	// 見えない項目は描かない。
	assert_eq!(app.boxes().len(), 2);
	assert_eq!(app.boxes()[1][1], 50.0);
	assert!(!wheel(&mut app, 10.0));
}

/// 指で動かすとクリックにならず、離した後も減速しながら動くことを確認する。
#[test]
fn touch_scrolls_and_keeps_moving() {
	let mut app = list();

	app.pointer(PointerKind::Touch, PointerPhase::Down, 10.0, 90.0);

	for step in 1..5 {
		app.advance(16.0);
		app.pointer(
			PointerKind::Touch,
			PointerPhase::Move,
			10.0,
			90.0 - 15.0 * step as f32,
		);
	}

	let before = app.engine.semantics()[0].bounds.y;

	app.pointer(PointerKind::Touch, PointerPhase::Up, 10.0, 30.0);
	assert!(app.record.borrow().frame_requested);
	app.advance(50.0);
	let after = app.engine.semantics()[0].bounds.y;

	assert!(after < before, "{after} {before}");

	for _ in 0..300 {
		app.advance(16.0);
	}

	app.record.borrow_mut().frame_requested = false;
	app.engine.frame();
	assert!(!app.record.borrow().frame_requested);
}

/// 入力欄を1つ持つ画面を作り、フォーカスする。`onInput` の値は `globalThis.last` に残る。
fn input(props: &str) -> App {
	let mut app = App::new();
	let code = format!(
		"const v = globalThis.__ruvo;
		v.commit([['create',1,'view'],['create',2,'input'],{props}['insert',1,2,null],
			['create',3,'text'],['text',4,''],['insert',3,4,null],['insert',1,3,null],['root',1]]);
		v.onEvent((id, type, e) => {{
			if (type === 'input') v.commit([['prop',2,'value',e.value],['setText',4,`<${{e.value}}>`]]);
		}});"
	);
	let css = "input{padding:0;border:none;height:20px;width:100px}";

	app.update(vec![common::module("src/App.tsx", &code)], css);
	app.click(1.0, 10.0);
	app
}

/// 状態を短く作る。
fn state(text: &str, selection: Range<usize>) -> Option<TextInputState> {
	Some(TextInputState {
		text: text.into(),
		selection,
		composing: None,
	})
}

/// 日本語の変換から確定までが、アプリと画面に届くことを確認する。
#[test]
fn composition_reaches_the_app() {
	let mut app = input("['prop',2,'type','email'],");
	let reported = app.record.borrow().text_input.unwrap();

	assert_eq!(reported.kind, TextInputKind::Email);
	app.engine.set_composing("にほ", 2..2);
	assert_eq!(app.texts(), ["にほ", "<にほ>"]);
	app.engine.replace_text(None, "日本");
	assert_eq!(app.engine.text_input_state(), state("日本", 2..2));
	assert_eq!(app.texts(), ["日本", "<日本>"]);
	assert_eq!(app.engine.text_rects(1..1)[0].x, 10.0);
	assert_eq!(
		app.engine
			.text_position_at(ruvo_platform::Point { x: 11.0, y: 5.0 }),
		1
	);
	// 長い文字では、キャレットが見える位置までずれる。
	app.engine.replace_text(None, "123456789012");
	app.engine.frame();
	assert!(app.engine.text_rects(14..14)[0].x <= 100.0);
}

/// 編集の命令と、クリップボードを確認する。
#[test]
fn edit_commands_change_the_text() {
	let mut app = input("");

	app.engine.replace_text(None, "ab cd");
	assert!(app.engine.edit(EditCommand::Backspace));
	app.engine.edit(EditCommand::Move {
		to: Motion::WordLeft,
		extend: true,
	});
	assert_eq!(app.engine.text_input_state(), state("ab c", 3..4));
	app.engine.edit(EditCommand::Cut);
	app.engine.edit(EditCommand::Move {
		to: Motion::Start,
		extend: false,
	});
	app.engine.edit(EditCommand::Paste);
	assert_eq!(app.engine.text_input_state(), state("cab ", 1..1));
	// 物理キーだけでは編集しない。
	app.key("Backspace");
	assert_eq!(app.engine.text_input_state(), state("cab ", 1..1));
	app.key("Escape");
	assert_eq!(app.engine.text_input_state(), None);
	assert_eq!(app.record.borrow().text_input, None);
	assert!(!app.engine.edit(EditCommand::Backspace));
}

/// パスワードは、画面にもクリップボードにも出ないことを確認する。
#[test]
fn passwords_stay_hidden() {
	// 通常のテスト用 input は値を別の Text にそのまま表示するので、ここでは欄だけを作る。
	let mut app = App::new();
	let code = "globalThis.__ruvo.commit([['create',1,'view'],['create',2,'input'],
		['prop',2,'type','password'],['prop',2,'aria-label','合言葉'],['insert',1,2,null],['root',1]]);";

	app.update(
		vec![common::module("src/App.tsx", code)],
		"input{height:32px;width:200px}",
	);
	assert!(app.engine.accessibility_activate(2));
	app.engine.replace_text(None, "秘密");
	assert_eq!(app.texts()[0], "••");
	app.engine.edit(EditCommand::SelectAll);
	app.engine.edit(EditCommand::Copy);
	assert_eq!(app.record.borrow().clipboard, "");
	let nodes = app.engine.semantics();

	assert_eq!(nodes[0].label, "合言葉");
	assert_eq!(nodes[0].value, None);
	assert!(
		!ruvo_engine::encode_semantics(&nodes)
			.unwrap()
			.contains("秘密")
	);
}

/// Tabで順に移り、Enterでボタンが押せることを確認する。
#[test]
fn keyboard_moves_the_focus() {
	let mut app = list();

	assert!(app.key("Tab"));
	assert!(app.key("Tab"));
	assert!(app.key("Tab"));
	app.engine.frame();
	// 3つ目の項目が見える位置までスクロールする。
	assert_eq!(app.engine.semantics()[2].bounds.y, 50.0);
	assert!(app.engine.semantics()[2].focused);
	assert!(app.key("Enter"));
	assert!(!app.key("a"));
}

/// 画面を切り替えた後に、隠れたボタンへ Enter を送ったり編集を続けたりしない。
#[test]
fn hidden_controls_release_the_keyboard() {
	let mut buttons = list();

	assert!(buttons.key("Tab"));
	buttons.update(vec![], ".list{display:none}");
	buttons.engine.frame();
	assert!(!buttons.key("Enter"));
	assert!(!buttons.key("Tab"));
	buttons.update(vec![], ".list{display:flex}");
	buttons.engine.frame();
	assert!(buttons.engine.semantics().iter().all(|node| !node.focused));
	assert!(buttons.key("Tab"));
	assert!(buttons.key("Enter"));

	let mut editor = input("");

	assert!(editor.engine.text_input_state().is_some());
	editor.update(vec![], "view{display:none}");
	editor.engine.frame();
	assert!(editor.engine.text_input_state().is_none());
	assert!(editor.record.borrow().text_input.is_none());
}

/// 描画を待っている間に届いた編集でも、消えた入力先へ文字を追加しない。
#[test]
fn pending_style_cancels_input_before_the_next_frame() {
	let mut editor = input("");

	editor.engine.apply_update(ruvo_protocol::Update {
		allow_http: false,
		rev: 2,
		reset_state: false,
		full_assets: false,
		entry: "src/App.tsx".into(),
		modules: vec![],
		styles: vec![ruvo_protocol::Style {
			id: "src/App.css".into(),
			css: "input{visibility:hidden}".into(),
		}],
		assets: vec![],
		removed: vec![],
	});
	editor.engine.replace_text(None, "前の画面への入力");
	assert!(editor.engine.text_input_state().is_none());
	assert!(editor.record.borrow().text_input.is_none());
	assert!(!editor.texts().iter().any(|line| line.contains("入力")));
}

/// キーのハンドラーが表示を切り替えた場合は、既定のクリックと二重に実行しない。
#[test]
fn switching_screens_during_keydown_cancels_click() {
	let mut app = App::new();
	let code = r#"
		const v = globalThis.__ruvo;
		v.commit([['create',1,'view'],['create',2,'button'],['insert',1,2,null],['root',1]]);
		v.onEvent((id, type, e) => {
			if (type === 'keydown' && e.key === 'Enter') v.commit([['prop',1,'style','display:none']]);
			if (type === 'blur' || type === 'click') console.log(type);
		});
	"#;

	app.update(
		vec![common::module("src/App.tsx", code)],
		"button{height:40px}",
	);
	assert!(app.key("Tab"));
	app.key("Enter");
	app.engine.frame();
	assert_eq!(app.record.borrow().logs, ["blur"]);
}

/// 押下から指を離すまでの間に画面を隠した場合、長押しもクリックも発生しない。
#[test]
fn switched_screens_cancel_pending_gestures() {
	for (hide_on, delay) in [("pointerdown", 1000.0), ("pointerup", 0.0), ("focus", 0.0)] {
		let mut app = App::new();
		let code = format!(
			r#"
			const v = globalThis.__ruvo;
			v.commit([['create',1,'view'],['create',2,'button'],['insert',1,2,null],['root',1]]);
			v.onEvent((id, type) => {{
				if (type === '{hide_on}') v.commit([['prop',1,'style','display:none']]);
				if (type === 'click' || type === 'longpress') console.log(type);
			}});
		"#
		);

		app.update(
			vec![common::module("src/App.tsx", &code)],
			"button{height:40px}",
		);
		app.pointer(PointerKind::Touch, PointerPhase::Down, 5.0, 5.0);
		app.advance(delay);
		app.pointer(PointerKind::Touch, PointerPhase::Up, 5.0, 5.0);
		assert!(app.record.borrow().logs.is_empty(), "{hide_on}");
		assert!(!app.engine.accessibility_activate(2));
	}
}

/// 表示中のボタンは短いタップと長押しを区別し、1 回だけ通知する。
#[test]
fn visible_gestures_still_fire_once() {
	let mut app = App::new();
	let code = r#"
		const v = globalThis.__ruvo;
		v.commit([['create',1,'view'],['create',2,'button'],['insert',1,2,null],['root',1]]);
		v.onEvent((id, type) => {
			if (type === 'click' || type === 'longpress') console.log(type);
			// SDK は、長押しのハンドラーが動いたことをこう伝える。
			return type === 'longpress' ? 'heard' : undefined;
		});
	"#;

	app.update(
		vec![common::module("src/App.tsx", code)],
		"button{height:40px}",
	);

	for delay in [10.0, 1000.0] {
		app.pointer(PointerKind::Touch, PointerPhase::Down, 5.0, 5.0);
		app.advance(delay);
		app.pointer(PointerKind::Touch, PointerPhase::Up, 5.0, 5.0);
	}

	assert_eq!(app.record.borrow().logs, ["click", "longpress"]);
}

/// 無効になった祖先の下でフォーカスを取り直したり、ボタンを押したりしない。
#[test]
fn disabled_parent_blocks_pointer_and_keyboard() {
	let mut app = App::new();
	let code = r#"
		const v = globalThis.__ruvo;
		v.commit([['create',1,'view'],['create',2,'button'],['insert',1,2,null],['root',1]]);
		v.onEvent((id, type) => {
			if (type === 'pointerdown') v.commit([['prop',1,'disabled',true]]);
			if (type === 'focus' || type === 'click') console.log(type);
		});
	"#;

	app.update(
		vec![common::module("src/App.tsx", code)],
		"button{height:40px}",
	);
	app.pointer(PointerKind::Touch, PointerPhase::Down, 5.0, 5.0);
	app.pointer(PointerKind::Touch, PointerPhase::Up, 5.0, 5.0);
	app.click(5.0, 5.0);
	assert!(!app.key("Tab"));
	assert!(!app.key("Enter"));
	assert!(!app.engine.accessibility_activate(2));
	assert!(app.record.borrow().logs.is_empty());
}

/// 逆向きの範囲を渡すと、終わりがキャレットになることを確認する。
#[test]
fn selection_can_be_reversed() {
	let mut app = input("['prop',2,'value','abcd'],");

	app.engine.set_selection(Range { start: 3, end: 1 });
	assert_eq!(app.engine.text_input_state(), state("abcd", 1..3));
	let to = Motion::Left;

	app.engine.edit(EditCommand::Move { to, extend: true });
	assert_eq!(app.engine.text_input_state(), state("abcd", 0..3));
}

/// 同じ値の書き戻しではホストに知らせず、アプリが文字を変えたときだけ知らせることを確認する。
#[test]
fn only_real_changes_reach_the_ime() {
	let mut app = input("");

	// 入力欄を押してキャレットを置いた分は数えない。
	app.record.borrow_mut().text_input_changes = 0;
	app.engine.set_composing("に", 1..1);
	app.engine.replace_text(None, "日");
	assert_eq!(app.engine.text_input_state(), state("日", 1..1));
	assert_eq!(app.record.borrow().text_input_changes, 0);
	let code = "globalThis.__ruvo.commit([['prop',2,'value','本']]);";

	app.update(vec![common::module("src/App.tsx", code)], "");
	assert_eq!(app.record.borrow().text_input_changes, 1);
}

/// 元に戻した文字がアプリに届き、書き戻しで履歴を失わないことを確認する。
#[test]
fn undo_reaches_the_app() {
	let mut app = input("");

	assert!(!app.engine.can_undo());
	app.engine.set_composing("に", 1..1);
	app.engine.replace_text(None, "日");
	app.engine.replace_text(None, "a");
	assert!(app.engine.edit(EditCommand::Undo));
	assert_eq!(app.texts(), ["日", "<日>"]);
	assert!(app.engine.can_undo() && app.engine.can_redo());
	app.engine.edit(EditCommand::Undo);
	assert_eq!(app.engine.text_input_state(), state("", 0..0));
	app.engine.edit(EditCommand::Redo);
	app.engine.edit(EditCommand::Redo);
	assert_eq!(app.texts(), ["日a", "<日a>"]);
	// 切り取りと貼り付けは、打った文字とは別に戻る。
	app.engine.edit(EditCommand::SelectAll);
	app.engine.edit(EditCommand::Cut);
	app.engine.edit(EditCommand::Paste);
	app.engine.edit(EditCommand::Undo);
	assert_eq!(app.engine.text_input_state(), state("", 0..0));
	app.engine.edit(EditCommand::Undo);
	assert_eq!(app.engine.text_input_state(), state("日a", 0..2));
}

/// 隠す入力欄では、消した文字を履歴に残さないことを確認する。
#[test]
fn passwords_have_no_history() {
	let mut app = input("['prop',2,'type','password'],");

	app.engine.replace_text(None, "secret");
	app.engine.edit(EditCommand::Backspace);
	assert!(!app.engine.can_undo());
	app.engine.edit(EditCommand::Undo);
	assert_eq!(app.engine.text_input_state(), state("secre", 5..5));
}

/// 欄の属性をアプリの更新で変える。
fn set_prop(app: &mut App, name: &str, value: &str) {
	let code = format!("globalThis.__ruvo.commit([['prop',2,'{name}','{value}']]);");

	app.update(vec![common::module("src/App.tsx", &code)], "");
}

/// 同じ文字を確定した後のアプリの変更は、前の入力に混ぜないことを確認する。
#[test]
fn unchanged_input_ends_before_app_changes() {
	let mut app = input("");

	app.engine.set_composing("日", 1..1);
	app.engine.replace_text(None, "日");
	set_prop(&mut app, "value", "別の文書");
	assert!(!app.engine.can_undo());
	app.engine.edit(EditCommand::Undo);
	assert_eq!(app.engine.text_input_state().unwrap().text, "別の文書");
}

/// 文字を隠す欄に変わった時点で、それまでの履歴を忘れることを確認する。
#[test]
fn becoming_a_password_forgets_the_history() {
	let mut app = input("");

	app.engine.replace_text(None, "secret");
	assert!(app.engine.can_undo());
	set_prop(&mut app, "type", "password");
	assert!(!app.engine.can_undo());
}

/// 1行の欄では、改行の命令を使わずに返すことを確認する。
#[test]
fn single_line_inputs_ignore_newlines() {
	let mut app = input("");

	app.engine.replace_text(None, "a");
	assert!(!app.engine.edit(EditCommand::InsertNewline));
	assert_eq!(app.engine.text_input_state(), state("a", 1..1));
}

/// `autoFocus` は押さなくても入力を始め、`maxLength` と `readOnly` は利用者の入力だけを抑える。
#[test]
fn input_limits_apply_to_typing() {
	let mut app = input("['prop',2,'maxLength',2],");

	app.engine.replace_text(None, "abc");
	assert_eq!(app.engine.text_input_state(), state("ab", 2..2));

	let mut app = input("['prop',2,'readOnly',true],");

	app.engine.replace_text(None, "abc");
	assert_eq!(app.engine.text_input_state(), state("", 0..0));

	let mut app = App::new();
	let code = "globalThis.__ruvo.commit([['create',1,'view'],['create',2,'input'],
		['prop',2,'autoFocus',true],['insert',1,2,null],['root',1]]);";

	app.update(
		vec![common::module("src/App.tsx", code)],
		"input{height:20px}",
	);
	app.engine.frame();
	assert_eq!(app.engine.text_input_state(), state("", 0..0));
}
