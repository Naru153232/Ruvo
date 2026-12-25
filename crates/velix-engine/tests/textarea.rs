//! 複数行の入力欄の、改行、折り返し、上下の移動、スクロールを確認する。

mod common;

use common::App;
use velix_engine::{EditCommand, Motion};
use velix_platform::{Command, Event, WheelEvent};

/// 幅が10文字、高さが3行の欄を作り、フォーカスする。`onInput` の値は欄に書き戻す。
fn textarea(value: &str) -> App {
	let mut app = App::new();
	let code = format!(
		"const v = globalThis.__velix;
		let scrolls = 0;
		v.commit([['create',1,'view'],['create',2,'textarea'],['prop',2,'value',{value:?}],
			['insert',1,2,null],['root',1]]);
		v.onEvent((id, type, e) => {{
			if (type === 'input') v.commit([['prop',2,'value',e.value]]);
			if (type === 'scroll') v.commit([['prop',2,'aria-label',String(scrolls += 1)]]);
		}});"
	);
	let css = "textarea{padding:0;border:none;height:60px;width:100px}";

	app.update(vec![common::module("src/App.tsx", &code)], css);
	app.click(1.0, 10.0);
	app
}

/// 文字とキャレットの位置を返す。
fn caret(app: &App) -> (String, usize) {
	let state = app.engine.text_input_state().unwrap();

	(state.text, state.selection.end)
}

/// キャレットを動かし、位置を返す。
fn go(app: &mut App, to: Motion) -> usize {
	assert!(app.engine.edit(EditCommand::Move { to, extend: false }));
	caret(app).1
}

/// 画面でのキャレットの左上の位置を返す。
fn caret_point(app: &mut App) -> (f32, f32) {
	app.engine.frame();
	let at = caret(app).1;
	let rect = app.engine.text_rects(at..at)[0];

	(rect.x, rect.y)
}

/// 改行を入れられ、貼り付けた文字の改行もそろえて残すことを確認する。
#[test]
fn newlines_are_kept() {
	let mut app = textarea("");

	app.engine.replace_text(None, "ab");
	assert!(app.engine.edit(EditCommand::InsertNewline));
	assert_eq!(caret_point(&mut app), (0.0, 20.0));

	app.record.borrow_mut().clipboard = "c\r\nd\re".into();
	app.engine.edit(EditCommand::Paste);
	assert_eq!(caret(&app).0, "ab\nc\nd\ne");
	assert!(app.record.borrow().text_input.unwrap().multiline);

	app.engine.edit(EditCommand::Undo);
	app.engine.edit(EditCommand::Undo);
	assert_eq!(caret(&app).0, "ab");
}

/// 上下に動くと、短い行を通っても元の横の位置に戻り、端では先頭と末尾へ行くことを確認する。
#[test]
fn vertical_moves_keep_the_column() {
	let mut app = textarea("abcdef\ngh\nijklmn");

	app.engine.set_selection(5..5);
	assert_eq!(go(&mut app, Motion::Down), 9);
	assert_eq!(go(&mut app, Motion::Down), 15);
	assert_eq!(go(&mut app, Motion::Down), 16);
	assert_eq!(go(&mut app, Motion::Up), 9);
	assert_eq!(go(&mut app, Motion::Left), 8);
	assert_eq!(go(&mut app, Motion::Up), 1);
	assert_eq!(go(&mut app, Motion::Up), 0);
	assert_eq!(go(&mut app, Motion::TextEnd), 16);

	let to = Motion::Up;

	app.engine.edit(EditCommand::Move { to, extend: true });
	let state = app.engine.text_input_state().unwrap();

	assert_eq!(state.selection, 9..16);
}

/// 折り返した行の先頭と末尾へ、行を変えずに動けることを確認する。
#[test]
fn line_edges_stay_on_the_wrapped_line() {
	let mut app = textarea("hello world\nab");

	app.engine.set_selection(2..2);
	assert_eq!(go(&mut app, Motion::End), 6);
	assert_eq!(caret_point(&mut app), (60.0, 0.0));
	assert_eq!(go(&mut app, Motion::End), 6);
	assert_eq!(go(&mut app, Motion::Start), 0);
	assert_eq!(go(&mut app, Motion::Down), 6);
	assert_eq!(caret_point(&mut app), (0.0, 20.0));
	assert_eq!(go(&mut app, Motion::End), 11);

	app.engine.edit(EditCommand::DeleteToStart);
	assert_eq!(caret(&app), ("hello \nab".into(), 6));
}

/// 行の先頭で行頭まで消すと、前の行とつながることを確認する。
#[test]
fn deleting_at_the_line_start_joins_lines() {
	let mut app = textarea("ab\ncd");

	app.engine.set_selection(3..3);
	app.engine.edit(EditCommand::DeleteToStart);
	assert_eq!(caret(&app), ("abcd".into(), 2));
}

/// クリックした行にキャレットを置き、折り返しの右側では前の行に残すことを確認する。
#[test]
fn clicks_choose_the_line() {
	let mut app = textarea("hello world\nab");

	// ダブルクリックにならないように、間を空ける。
	app.advance(1000.0);
	app.click(12.0, 30.0);
	assert_eq!(caret(&app).1, 7);
	app.advance(1000.0);
	app.click(95.0, 10.0);
	assert_eq!(caret(&app).1, 6);
	assert_eq!(caret_point(&mut app), (60.0, 0.0));
	app.advance(1000.0);
	app.click(95.0, 50.0);
	assert_eq!(caret(&app).1, 14);
}

/// 編集すると見える位置まで動き、ホイールで動かした後は編集するまで戻らないことを確認する。
#[test]
fn the_field_scrolls_to_the_caret() {
	let mut app = textarea("1\n2\n3\n4\n5");

	assert_eq!(go(&mut app, Motion::TextEnd), 9);
	assert_eq!(caret_point(&mut app), (10.0, 40.0));

	app.engine.handle(Event::Wheel(WheelEvent {
		x: 10.0,
		y: 10.0,
		delta_x: 0.0,
		delta_y: -100.0,
	}));
	assert_eq!(caret_point(&mut app), (10.0, 80.0));

	app.engine.replace_text(None, "\n");
	assert_eq!(caret_point(&mut app), (0.0, 40.0));

	// 中身が減ると、余分なスクロールも戻る。
	app.engine.edit(EditCommand::SelectAll);
	app.engine.replace_text(None, "x");
	assert_eq!(caret_point(&mut app), (10.0, 0.0));
	assert_eq!(app.engine.semantics()[0].label, "3");
}

/// 高さの指定がなければ `rows` の行数になり、文字は切り抜いた中に折り返して描くことを確認する。
#[test]
fn rows_decide_the_height() {
	let ops = "['create',1,'view'],['create',2,'textarea'],['insert',1,2,null],
		['create',3,'textarea'],['prop',3,'rows',4],['prop',3,'value','hello world'],
		['insert',1,3,null],['root',1]";
	let css = "view{align-items:flex-start} textarea{padding:5px;border:none;width:110px;background:#fff}";
	let mut app = App::with_ops(ops, css);

	assert_eq!(
		app.boxes(),
		[[0.0, 0.0, 110.0, 50.0], [0.0, 50.0, 110.0, 90.0]]
	);
	assert_eq!(app.texts(), ["hello", "world"]);

	let clips = |command: &&Command| matches!(command, Command::PushClip(_));
	let scene = app.engine.frame();

	// 画面全体と、2つの欄。
	assert_eq!(scene.commands.iter().filter(clips).count(), 3);
}

/// 隠した複数行の欄でも、行ごとの移動が元の文字の境界に止まることを確認する。
#[test]
fn hidden_text_moves_by_source_offsets() {
	let ops = "['create',1,'view'],['create',2,'textarea'],['prop',2,'type','password'],
		['prop',2,'value','aあb'],['insert',1,2,null],['root',1]";
	let mut app = App::with_ops(
		ops,
		"textarea{padding:0;border:none;width:200px;height:60px}",
	);
	let run = |app: &mut App, to: Motion| {
		go(app, to);
		caret_point(app)
	};

	app.click(25.0, 10.0);
	app.engine.set_selection(2..2);
	app.engine.frame();
	assert_eq!(caret_point(&mut app), (20.0, 0.0));

	assert_eq!(run(&mut app, Motion::Start), (0.0, 0.0));
	assert_eq!(run(&mut app, Motion::End), (30.0, 0.0));
	assert_eq!(run(&mut app, Motion::Up), (0.0, 0.0));
	assert_eq!(run(&mut app, Motion::Down), (30.0, 0.0));

	app.engine.replace_text(None, "!");
	assert_eq!(caret(&app), ("aあb!".into(), 4));
}

/// 表示する文字では最後の改行が行を増やさず、編集する欄では次の行を作ることを確認する。
#[test]
fn final_newline_only_opens_a_line_while_editing() {
	let height = |tag: &str, text: &str| {
		let ops = format!(
			"['create',1,'view'],['create',2,'text'],['prop',2,'class','{tag}'],['text',3,'{text}'],
			['insert',2,3,null],['insert',1,2,null],['root',1]"
		);
		let css = ".pre{white-space:pre} .wrap{white-space:pre-wrap} .line{white-space:pre-line}
			text{background:red}";

		App::with_ops(&ops, css).boxes()[0][3]
	};

	for mode in ["pre", "wrap", "line"] {
		assert_eq!(height(mode, "a\\n"), 20.0, "{mode}");
		assert_eq!(height(mode, "a\\r\\n"), 20.0, "{mode}");
		assert_eq!(height(mode, "\\n"), 20.0, "{mode}");
		assert_eq!(height(mode, "a\\n\\n"), 40.0, "{mode}");
	}

	let ops = "['create',1,'view'],['create',2,'textarea'],['prop',2,'value','a\\n'],
		['insert',1,2,null],['root',1]";
	let mut app = App::with_ops(
		ops,
		"textarea{padding:0;border:none;width:200px;height:60px}",
	);

	app.click(5.0, 50.0);
	app.engine.frame();
	assert_eq!(caret_point(&mut app), (0.0, 20.0));
}
