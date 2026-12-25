//! イベントの途中で画面が変わる場合と、更新の境目の動作を確認する。

mod common;

use common::{App, module};
use velix_platform::{Command, Event, PointerKind, PointerPhase, WheelEvent};
use velix_protocol::Update;

/// 命令で画面を作り、`handler` を `(id, type)` で呼ぶアプリを始める。
fn app(ops: &str, handler: &str, css: &str) -> App {
	let mut app = App::new();
	let code = format!(
		"const {{ commit, onEvent }} = globalThis.__velix;
		globalThis.clicks = 0;
		commit([{ops}]);
		onEvent((id, type) => {{ {handler} }});"
	);

	app.update(vec![module("src/App.tsx", &code)], css);
	assert_eq!(app.errors(), Vec::<String>::new());
	app
}

/// `(2, 2)` の位置でホイールを回す。
fn wheel(app: &mut App, delta_y: f32) {
	app.engine.handle(Event::Wheel(WheelEvent {
		x: 2.0,
		y: 2.0,
		delta_x: 0.0,
		delta_y,
	}));
}

/// 入れ子の一覧。1が根、2が一覧、3が中身、4が一覧の後ろ。
const NESTED: &str = "['create',1,'view'],['create',2,'view'],['prop',2,'class','list'],
	['create',3,'view'],['prop',3,'class','tall'],['insert',2,3,null],['insert',1,2,null],
	['create',4,'view'],['prop',4,'class','tall'],['insert',1,4,null],['root',1]";
const NESTED_CSS: &str =
	".list{height:100px;overflow:auto;flex-shrink:0} .tall{height:1000px;flex-shrink:0}";

/// スクロールの通知の中で画面を消しても、止まらないことを確認する。
#[test]
fn scroll_handlers_can_remove_the_screen() {
	let remove = "if (type === 'scroll') commit([['remove', 1]]);";
	let mut app = app(NESTED, remove, NESTED_CSS);

	wheel(&mut app, 2000.0);
	assert!(app.engine.frame().commands.is_empty());
}

/// フォーカスを見せるためのスクロールで画面を消しても、止まらないことを確認する。
#[test]
fn reveal_survives_removal() {
	let ops = NESTED.replace(
		"['root',1]",
		"['create',5,'button'],['insert',2,5,null],['root',1]",
	);
	let remove = "if (type === 'scroll') commit([['remove', 1]]);";
	let mut app = app(&ops, remove, NESTED_CSS);

	app.key("Tab");
	app.engine.frame();
	assert!(app.engine.frame().commands.is_empty());
}

/// フォーカスの通知の中で入力欄を消しても、止まらないことを確認する。
#[test]
fn focus_handlers_can_remove_the_input() {
	let ops = "['create',1,'view'],['create',2,'input'],['insert',1,2,null],['root',1]";
	let remove = "if (type === 'focus') commit([['remove', 2]]);";
	let mut app = app(ops, remove, "view{align-items:flex-start}");

	app.pointer(PointerKind::Touch, PointerPhase::Down, 5.0, 5.0);
	app.pointer(PointerKind::Touch, PointerPhase::Up, 5.0, 5.0);
	assert_eq!(app.engine.text_input_state(), None);
}

/// 消した文字列の上でマウスを動かしても、止まらないことを確認する。
#[test]
fn hover_ignores_removed_text() {
	let ops = "['create',1,'view'],['create',2,'text'],['create',3,'text'],['text',4,'aaaa'],
		['insert',3,4,null],['insert',2,3,null],['insert',1,2,null],['root',1]";
	let remove = "if (type === 'pointermove') commit([['remove', 3]]);";
	let mut app = app(ops, remove, "");

	for x in [5.0, 6.0, 7.0] {
		app.pointer(PointerKind::Mouse, PointerPhase::Move, x, 5.0);
	}

	assert_eq!(app.texts(), Vec::<String>::new());
}

/// フォーカスしたまま使えなくなったボタンが、キーで押せないことを確認する。
#[test]
fn disabled_buttons_ignore_keys() {
	let ops = "['create',1,'button'],['text',2,'0'],['insert',1,2,null],['root',1]";
	let click = "if (type === 'click') commit([['setText',2,`${++globalThis.clicks}`],
		['prop',1,'disabled',true]]);";
	let mut app = app(ops, click, "");

	app.key("Tab");
	app.key("Enter");
	app.key("Enter");
	assert_eq!(app.texts(), ["1"]);
}

/// まとめて消したモジュールを同じ内容で戻すと、また使えることを確認する。
#[test]
fn removed_modules_can_return() {
	let mut app = App::new();
	let parts = ["a", "b"].map(|name| {
		let code = format!("__export({{value: () => '{name}'}});");

		module(&format!("src/{name}.ts"), &code)
	});
	let main = "const value = __import('src/a.ts').value + __import('src/b.ts').value;
		globalThis.__velix.commit([['create',1,'view'],['text',2,value],['insert',1,2,null],['root',1]]);";
	let mut all = parts.to_vec();

	all.push(module("src/App.tsx", main));
	app.update(all, "");
	app.engine.apply_update(Update {
		reset_state: false,
		rev: 100,
		entry: "src/App.tsx".into(),
		modules: vec![module("src/App.tsx", "")],
		removed: vec!["src/a.ts".into(), "src/b.ts".into()],
		..Update::default()
	});
	let mut all = parts.to_vec();

	all.push(module("src/App.tsx", main));
	app.update(all, "");
	assert_eq!(app.errors(), Vec::<String>::new());
	assert_eq!(app.texts(), ["ab"]);
}

/// `@keyframes` だけを直しても、動いているものと終わったものに反映されることを確認する。
#[test]
fn keyframe_edits_are_applied() {
	let css = |to: f32| {
		format!(
			"@keyframes fade {{ from {{ opacity: 0 }} to {{ opacity: {to} }} }}
			view {{ background: red; animation: fade 100ms linear forwards }}"
		)
	};
	let mut app = App::with_ops("['create',1,'view'],['root',1]", &css(0.8));
	let opacity = |app: &mut App| {
		let commands = &app.engine.frame().commands;

		commands.iter().find_map(|command| match command {
			Command::PushOpacity(opacity) => Some((opacity * 100.0).round()),
			_ => None,
		})
	};

	app.advance(50.0);
	assert_eq!(opacity(&mut app), Some(40.0));
	app.update(Vec::new(), &css(0.4));
	assert_eq!(opacity(&mut app), Some(20.0));
	app.advance(100.0);
	assert_eq!(opacity(&mut app), Some(40.0));
	app.update(Vec::new(), &css(0.6));
	assert_eq!(opacity(&mut app), Some(60.0));
}

/// 文の途中の `visibility: hidden` が、場所を残して文字だけを隠すことを確認する。
#[test]
fn hidden_spans_keep_their_space() {
	let ops = "['create',1,'text'],['text',2,'aa'],['create',3,'text'],['prop',3,'class','x'],
		['text',4,'bb'],['insert',3,4,null],['text',5,'cc'],['insert',1,2,null],
		['insert',1,3,null],['insert',1,5,null],['root',1]";
	let shown = |css: &str| {
		let mut app = App::with_ops(ops, css);
		let commands = app.engine.frame().commands.clone();
		let runs = commands.into_iter().filter_map(|command| match command {
			Command::Text(run) => Some((run.text, run.style.color.a)),
			_ => None,
		});

		(
			runs.collect::<Vec<_>>(),
			app.engine.semantics()[0].label.clone(),
		)
	};
	let run = |text: &str, alpha: f32| (text.to_owned(), alpha);
	let (runs, label) = shown(".x{visibility:hidden}");

	assert_eq!(runs, [run("aa", 1.0), run("bb", 0.0), run("cc", 1.0)]);
	assert_eq!(label, "aacc");
	let (runs, label) = shown("text{visibility:hidden} .x{visibility:visible}");

	assert_eq!(runs, [run("aa", 0.0), run("bb", 1.0), run("cc", 0.0)]);
	assert_eq!(label, "bb");
}

/// スクロールした祖先の中の、固定した要素の位置が、描く位置と一致することを確認する。
#[test]
fn fixed_elements_report_their_drawn_place() {
	let ops = NESTED.replace(
		"['root',1]",
		"['create',5,'view'],['prop',5,'class','bar'],['create',6,'input'],
		['insert',5,6,null],['insert',4,5,null],['root',1]",
	);
	let css = format!(
		"{NESTED_CSS} .bar{{position:fixed;left:0;bottom:0;padding:5px}}
		input{{background:red;border:0}}"
	);
	let mut app = app(&ops, "", &css);
	let bounds = |app: &mut App| {
		app.engine.frame();
		app.engine.semantics()[0].bounds
	};
	let before = bounds(&mut app);

	wheel(&mut app, 2000.0);
	wheel(&mut app, 300.0);
	assert_eq!(bounds(&mut app), before);
	let [x, y, ..] = app.boxes()[0];

	assert_eq!((x, y), (before.x, before.y));
	// 固定した入力欄を選んでも、後ろの画面は動かない。
	app.key("Tab");
	assert_eq!(bounds(&mut app), before);
}
