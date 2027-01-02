//! 更新の適用、状態の保持、エラーからの復帰、イベントを確認する。

mod common;

use common::{App, module};
use ruvo_platform::{Command, Event, Lifecycle, PointerKind, PointerPhase, Viewport};
use ruvo_protocol::EngineMessage;

/// 状態を `globalThis` に残し、押すと数が増えるアプリ。
const COUNTER: &str = "
const label = __import('src/label.ts').label;
const state = (globalThis.state ??= { count: 0, started: 0 });
state.started++;
const { commit, onEvent } = globalThis.__ruvo;
if (state.started === 1) {
	commit([['create',1,'view'],['create',2,'button'],['text',3,''],['insert',2,3,null],
		['insert',1,2,null],['root',1]]);
}
const show = () => commit([['setText',3,`${label}${state.count}`]]);
onEvent((id, type) => { if (id === 2 && type === 'click') { state.count++; show(); } });
show();
";

/// 押すと数が増えるアプリを始める。
fn counter() -> App {
	let mut app = App::new();
	let label = module("src/label.ts", "__export({label: () => 'n='});");

	app.update(
		vec![label, module("src/App.tsx", COUNTER)],
		"view{align-items:flex-start}",
	);
	assert_eq!(app.texts(), ["n=0"]);
	app
}

/// クリックがJSに届き、画面が変わることを確認する。
#[test]
fn clicks_reach_the_app() {
	let mut app = counter();

	app.click(20.0, 10.0);
	assert_eq!(app.texts(), ["n=1"]);
	// ボタンの外では何も起きない。
	app.click(300.0, 200.0);
	assert_eq!(app.texts(), ["n=1"]);
}

/// 背面で支援技術から操作されたときは、一度だけ最新の内容を取得できる。
#[test]
fn background_accessibility_snapshot_does_not_resume_animation() {
	let mut app = counter();

	app.engine.handle(Event::Lifecycle(Lifecycle::Background));
	app.record.borrow_mut().frame_requested = false;
	assert!(app.engine.accessibility_activate(2));
	assert_eq!(app.texts(), ["n=0"]);
	app.engine.snapshot_frame();
	assert_eq!(app.texts(), ["n=1"]);
	assert_eq!(app.engine.semantics()[0].label, "n=1");
	assert!(!app.record.borrow().frame_requested);
}

/// 変わったモジュールと、それを使うものだけを評価し直し、状態が残ることを確認する。
#[test]
fn updates_keep_the_state() {
	let mut app = counter();

	app.click(20.0, 10.0);
	app.update(
		vec![module("src/label.ts", "__export({label: () => 'count '});")],
		"",
	);
	assert_eq!(app.texts(), ["count 1"]);
	// 同じコードの再送では、何も評価しない。
	app.engine.platform_mut();
	app.update(vec![module("src/App.tsx", COUNTER)], "");
	app.update(
		vec![module(
			"src/label.ts",
			"__export({label: () => `s${globalThis.state.started} `});",
		)],
		"",
	);
	assert_eq!(app.texts(), ["s2 1"]);
}

/// 構文エラーと実行時エラーのどちらでも前の画面が残り、直すと戻ることを確認する。
#[test]
fn errors_keep_the_previous_screen() {
	let mut app = counter();

	app.click(20.0, 10.0);
	app.update(vec![module("src/App.tsx", "\nconst = 1;")], "");
	assert_eq!(app.texts(), ["n=1"]);
	app.update(
		vec![module("src/label.ts", "\n\nthrow new TypeError('だめ');")],
		"",
	);
	let errors = app.errors();

	assert!(
		errors[0].starts_with("src/App.tsx:2: SyntaxError"),
		"{errors:?}"
	);
	// 壊れたままの `App.tsx` を、もう一度報告する。
	assert!(
		errors[1].starts_with("src/App.tsx:2: SyntaxError"),
		"{errors:?}"
	);
	app.update(vec![module("src/App.tsx", COUNTER)], "");
	let errors = app.errors();

	assert_eq!(errors[2], "src/label.ts:3: TypeError: だめ", "{errors:?}");
	// 前の画面は、エラーの間も操作できる。
	app.click(20.0, 10.0);
	assert_eq!(app.texts(), ["n=2"]);
	app.update(
		vec![module("src/label.ts", "__export({label: () => 'ok '});")],
		"",
	);
	assert_eq!(app.texts(), ["ok 2"]);
	assert_eq!(app.errors().len(), 3);
	let last = app.record.borrow().sent.last().cloned();

	assert!(
		matches!(last, Some(EngineMessage::Applied { rev: 5, .. })),
		"{last:?}"
	);
}

/// CSSだけの更新ではJSを動かさず、画面だけが変わることを確認する。
#[test]
fn style_updates_do_not_run_scripts() {
	let mut app = counter();

	app.click(20.0, 10.0);
	app.update(
		Vec::new(),
		"view{align-items:flex-start} button{width:200px;padding:0}",
	);
	assert_eq!(app.boxes()[0], [0.0, 0.0, 200.0, 20.0]);
	assert_eq!(app.texts(), ["n=1"]);
	app.update(Vec::new(), "button{column-count:2}");
	let logs = app.record.borrow().logs.clone();

	assert!(
		logs.iter().any(|log| log.starts_with("src/App.css:1: ")),
		"{logs:?}"
	);
}

/// イベント処理中の例外は、`rev` を付けずに報告することを確認する。
#[test]
fn event_errors_are_reported_without_a_revision() {
	let mut app = App::new();
	let code = "const v = globalThis.__ruvo;
		v.commit([['create',1,'view'],['root',1]]);
		v.onEvent((id, type) => { if (type === 'click') throw new Error('失敗'); });";

	app.update(vec![module("src/App.tsx", code)], "");
	app.click(5.0, 5.0);
	let last = app.record.borrow().sent.last().cloned();
	let Some(EngineMessage::Error(error)) = last else {
		panic!("{last:?}");
	};

	assert_eq!((error.rev, error.line), (None, Some(3)), "{error:?}");
	assert_eq!(error.message, "Error: 失敗");
}

/// タイマーと描画前の処理が動き、背面では止まることを確認する。
#[test]
fn timers_and_frames_follow_the_lifecycle() {
	let mut app = App::new();
	let code = "const v = globalThis.__ruvo;
		v.commit([['create',1,'text'],['text',2,'a'],['insert',1,2,null],['root',1]]);
		setTimeout((text) => v.commit([['setText',2,text]]), 100, 'b');
		requestAnimationFrame(() => Promise.resolve().then(() => v.commit([['setText',2,'raf']])));";

	app.update(vec![module("src/App.tsx", code)], "");
	assert_eq!(app.texts(), ["raf"]);
	app.engine.handle(Event::Lifecycle(Lifecycle::Background));
	app.advance(500.0);
	assert_eq!(app.record.borrow().wake, None);
	app.engine.handle(Event::Lifecycle(Lifecycle::Active));
	app.advance(1.0);
	assert_eq!(app.texts(), ["b"]);
	app.record.borrow_mut().frame_requested = false;
	app.advance(1000.0);
	// 何も変わらなければ描画を頼まない。
	assert!(!app.record.borrow().frame_requested);
}

/// 押している間だけ `:active` が効き、遷移が時間どおりに進むことを確認する。
#[test]
fn active_state_animates() {
	let ops = "['create',1,'button'],['root',1]";
	let css = "button{transition:transform 100ms linear} button:active{transform:scale(0.5)}";
	let mut app = App::with_ops(ops, css);
	let scale = |app: &mut App| {
		let commands = &app.engine.frame().commands;

		commands.iter().find_map(|command| match command {
			Command::PushTransform(transform) => Some(transform.0[0]),
			_ => None,
		})
	};

	assert_eq!(scale(&mut app), None);
	app.pointer(PointerKind::Touch, PointerPhase::Down, 5.0, 5.0);
	app.engine.frame();
	app.advance(50.0);
	assert_eq!(scale(&mut app), Some(0.75));
	app.advance(60.0);
	assert_eq!(scale(&mut app), Some(0.5));
	app.record.borrow_mut().frame_requested = false;
	app.engine.frame();
	assert!(!app.record.borrow().frame_requested);
	app.pointer(PointerKind::Touch, PointerPhase::Up, 5.0, 5.0);
	app.engine.frame();
	app.advance(200.0);
	assert_eq!(scale(&mut app), None);
}

/// 画面の大きさが変わると、配置とアプリの両方に伝わることを確認する。
#[test]
fn viewport_changes_are_applied() {
	let mut app = App::new();
	let code = "const v = globalThis.__ruvo;
		v.commit([['create',1,'view'],['prop',1,'class','a'],['text',2,`${v.viewport.width}`],
			['insert',1,2,null],['root',1]]);
		v.onEvent((id, type, e) => v.commit([['setText',2,`${e.width} ${e.orientation}`]]));";
	let css = ".a{padding-top:env(safe-area-inset-top)} @media(max-width:200px){.a{padding:1px}}";

	app.update(vec![module("src/App.tsx", code)], css);
	assert_eq!(app.texts(), ["400"]);
	app.engine
		.handle(Event::Viewport(Viewport::new(150.0, 300.0, 2.0)));
	assert_eq!(app.texts(), ["150 portrait"]);
	assert_eq!(app.engine.frame().scale, 2.0);
}

/// 一度だけのアニメーションが終わると、最後の見た目のまま描画の依頼が止まることを確認する。
#[test]
fn finished_animations_stop_drawing() {
	for (fill, last) in [("", None), ("forwards", Some(0.5))] {
		let css = format!(
			"@keyframes fade {{ from {{ opacity: 0.1 }} to {{ opacity: 0.5 }} }}
			view {{ background: red; animation: fade 100ms linear {fill} }}"
		);
		let mut app = App::with_ops("['create',1,'view'],['root',1]", &css);

		app.advance(50.0);
		assert!(app.record.borrow().frame_requested);
		app.advance(100.0);
		app.record.borrow_mut().frame_requested = false;
		app.advance(16.0);
		assert!(!app.record.borrow().frame_requested);
		let commands = &app.engine.frame().commands;
		let opacity = commands.iter().find_map(|command| match command {
			Command::PushOpacity(opacity) => Some(*opacity),
			_ => None,
		});

		assert_eq!(opacity, last);
	}
}

/// 子と親に同時に印が付いても、子が親の新しい値を継承することを確認する。
#[test]
fn children_inherit_when_both_change() {
	let ops = "['create',1,'view'],['create',2,'view'],['create',3,'text'],['text',4,'a'],
		['insert',3,4,null],['insert',2,3,null],['insert',1,2,null],['root',1]";
	let css = ".big{font-size:30px} .x{padding:1px}";
	let mut app = App::with_ops(ops, css);
	let code = "globalThis.__ruvo.commit([['prop',3,'class','x'],['prop',2,'class','big']]);";

	app.update(vec![module("src/App.tsx", code)], "");
	let size = app.engine.frame().commands.iter().find_map(|c| match c {
		Command::Text(run) => Some(run.style.size),
		_ => None,
	});

	assert_eq!(size, Some(30.0));
}

/// 読み上げの対象外にした部分のボタンは、古い番号からも押せない。
#[test]
fn hidden_elements_are_not_accessible() {
	let mut app = counter();

	app.update(
		vec![module(
			"src/App.tsx",
			r#"
		globalThis.__ruvo.commit([['prop',1,'aria-hidden',true]]);
	"#,
		)],
		"",
	);
	assert!(app.engine.semantics().is_empty());
	assert!(!app.engine.accessibility_activate(2));
}

/// JS の時計だけが動いても、画面を渡し直さない。途中の明示要求や最後の非同期の変更は描く。
#[test]
fn idle_frames_keep_callbacks_and_present_changes() {
	let mut app = App::new();
	let code = "const v = globalThis.__ruvo;
		v.commit([['create',1,'text'],['text',2,'a'],['insert',1,2,null],['root',1]]);
		let count = 0;
		const step = () => {
			if (++count < 5) requestAnimationFrame(step);
			else Promise.resolve().then(() => v.commit([['setText',2,'完了']]));
		};
		requestAnimationFrame(step);";

	app.update(vec![module("src/App.tsx", code)], "");
	app.record.borrow_mut().frame_requested = false;
	assert!(app.engine.frame_for_display().is_none());
	assert!(app.record.borrow().frame_requested);
	app.engine.invalidate();
	assert!(app.engine.frame_for_display().is_some());
	assert!(app.engine.frame_for_display().is_none());
	app.record.borrow_mut().frame_requested = false;
	assert!(app.engine.frame_for_display().is_some());
	assert!(!app.record.borrow().frame_requested);
	assert_eq!(app.texts(), ["完了"]);
	// 描画面が張り替えられてホストが呼び直すときには、同じ画面を返す。
	assert!(app.engine.frame_for_display().is_some());
}

/// 命令が前と同じ更新では画素を描かせず、ホストの持つ画素が使えないときは必ず描かせる。
#[test]
fn unchanged_commands_do_not_ask_for_a_repaint() {
	let mut app = App::new();
	let code =
		"const v = globalThis.__ruvo, list = [['data-note','a'],['style','background:blue']];
		v.commit([['create',1,'view'],['prop',1,'style','background:red'],['root',1]]);
		v.onEvent((id, type) => {
			if (type === 'keydown') v.commit([['prop',1,...list.shift()]]);
		});";

	app.update(vec![module("src/App.tsx", code)], "");
	assert!(app.engine.take_repaint());

	for expected in [false, true] {
		app.key("x");
		assert!(app.engine.frame_for_display().is_some());
		assert_eq!(app.engine.take_repaint(), expected);
	}

	// 取り出すまでは、変化のない描画が続いても残る。
	app.engine.invalidate();
	app.engine.frame();
	assert!(app.engine.take_repaint());
	assert!(app.engine.frame_for_display().is_some());
	assert!(app.engine.take_repaint());
	app.engine
		.handle(Event::Viewport(Viewport::new(400.0, 300.0, 2.0)));
	app.engine.frame();
	assert!(app.engine.take_repaint());
}
