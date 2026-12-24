//! 本物の Engine と QuickJS を使い、Android なしでホスト全体を動かす。

#![cfg(feature = "development")]

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use velix_platform::{Lifecycle, LogLevel, RenderError};
use velix_protocol::{Module, ServerMessage, Style, Update};
use velix_render_cpu::Frame;
use velix_shell_android::host::Host;
use velix_shell_android::keys;
use velix_shell_android::motion::{Motion, Pointer};
use velix_shell_android::output::Output;
use velix_shell_android::services::{Image, Services, Surface};
use velix_shell_android::viewport::WindowMetrics;

/// 記録とクリップボードを覚えるだけの OS。
#[derive(Default)]
struct FakeOs {
	logs: RefCell<Vec<String>>,
	clipboard: RefCell<Option<String>>,
}

impl Services for FakeOs {
	/// 記録をためる。
	fn log(&self, _level: LogLevel, message: &str) {
		self.logs.borrow_mut().push(message.to_owned());
	}
	/// クリップボードを読む。
	fn read_clipboard(&self) -> Option<String> {
		self.clipboard.borrow().clone()
	}
	/// クリップボードに書く。
	fn write_clipboard(&self, text: &str) -> Result<(), velix_platform::DeviceError> {
		*self.clipboard.borrow_mut() = Some(text.to_owned());
		Ok(())
	}
	/// 画像は読めない。
	fn decode_image(&self, _data: &[u8]) -> Option<Image> {
		None
	}
}

/// 表示した回数を数える描画面。`broken` なら失敗する。
struct FakeSurface {
	shown: Rc<Cell<u32>>,
	broken: bool,
}

impl Surface for FakeSurface {
	/// 画素の数が大きさと合うことを確かめて数える。
	fn present(&mut self, frame: Frame<'_>) -> Result<(), RenderError> {
		assert_eq!(
			frame.pixels.len(),
			(frame.width * frame.height * 4) as usize
		);

		if self.broken {
			return Err(RenderError("失われた".into()));
		}

		self.shown.set(self.shown.get() + 1);
		Ok(())
	}
}

/// 幅200、高さ400、倍率2の画面を返す。
fn metrics() -> WindowMetrics {
	WindowMetrics {
		width: 400.0,
		height: 800.0,
		density: 2.0,
		bars: [0.0; 4],
		ime_bottom: 0.0,
		dark: false,
		reduced_motion: false,
		font_scale: 1.0,
		high_contrast: false,
		fold: None,
	}
}

/// 動いているホストと、その相手。
struct App {
	host: Host,
	os: Rc<FakeOs>,
	shown: Rc<Cell<u32>>,
}

impl App {
	/// 上に高さ50の入力欄が2つ、その下にボタンがあるアプリを前面に出す。
	fn new() -> Self {
		let os = Rc::new(FakeOs::default());
		let host = Host::new(os.clone(), None, &metrics(), "ja-JP", || {}).unwrap();
		let shown = Rc::new(Cell::new(0));
		let mut app = Self { host, os, shown };

		app.host.lifecycle(Lifecycle::Active);
		app.attach(false);
		app.host.receive(&update(APP));
		app.host.draw();
		app
	}

	/// 描画面を渡す。
	fn attach(&mut self, broken: bool) {
		let shown = self.shown.clone();

		self.host
			.set_surface(Some(Box::new(FakeSurface { shown, broken })));
	}

	/// 指を1本動かす。`action` は MotionEvent の番号、位置は論理ピクセル。
	fn touch(&mut self, action: i32, x: f32, y: f32) {
		self.fingers(action, 0, &[(0, x, y)]);
	}

	/// 触れている指すべての番号と位置を渡す。`index` は、触れるか離した指の並び順。
	fn fingers(&mut self, action: i32, index: usize, fingers: &[(i32, f32, f32)]) {
		let pointers = fingers.iter().map(|&(id, x, y)| Pointer {
			id,
			tool: 1,
			x: x * 2.0,
			y: y * 2.0,
			pen: Default::default(),
		});

		self.host.motion(&Motion {
			action,
			index,
			density: 2.0,
			size: (400.0, 800.0),
			pointers: pointers.collect(),
			..Motion::default()
		});
	}

	/// 指で触れて離し、描いた後の依頼を返す。位置は論理ピクセル。
	fn tap(&mut self, x: f32, y: f32) -> Output {
		for action in [0, 1] {
			self.touch(action, x, y);
		}

		self.host.draw();
		self.host.take_output()
	}

	/// 物理キーを押して離し、使われたかを返す。
	fn key(&mut self, code: i32, unicode: i32, meta: i32) -> bool {
		let mut event = |down| {
			let event = keys::event(code, unicode, meta, down, 0).unwrap();

			self.host.key(event, unicode)
		};
		let used = event(true);

		event(false);
		used
	}

	/// 編集中の欄の文字を返す。
	fn text(&self) -> String {
		self.host
			.text_state()
			.map(|(text, _)| text)
			.unwrap_or_default()
	}

	/// アプリが console に出したものを返す。
	fn logs(&self) -> Vec<String> {
		self.os.logs.borrow().clone()
	}
}

/// 2つの入力欄と、値を書き換えるボタン。イベントは console に出す。
const APP: &str = "
const { commit, onEvent } = globalThis.__velix;
commit([['create',1,'view'],['create',2,'input'],['create',3,'input'],['create',4,'button'],
	['insert',1,2,null],['insert',1,3,null],['insert',1,4,null],['root',1]]);
onEvent((id, type, payload) => {
	if (id === 4 && type === 'click') commit([['prop',2,'value','changed']]);
	if (type === 'keydown' && payload.key === 'GoBack') { console.log('back'); return globalThis.used; }
	if (type === 'keydown' && payload.key === 'Enter') console.log('enter');
	if (type === 'pause' || type === 'resume' || type === 'memorywarning') console.log(type);
});
";

/// 開発サーバーが送る形の更新を作る。
fn update(code: &str) -> String {
	ServerMessage::Update(Update {
		reset_state: false,
		rev: 1,
		entry: "src/App.tsx".into(),
		modules: vec![Module {
			id: "src/App.tsx".into(),
			code: code.into(),
			map: None,
		}],
		styles: vec![Style {
			id: "src/App.css".into(),
			css: "input, button { height: 50px; width: 200px }".into(),
		}],
		removed: vec![],
		..Update::default()
	})
	.to_json()
}

/// 接続設定がなければ説明を出し、更新が届くと消す。
#[test]
fn shows_a_status_until_the_first_update() {
	let os = Rc::new(FakeOs::default());
	let mut host = Host::new(os, None, &metrics(), "ja-JP", || {}).unwrap();

	assert!(host.take_output().status);
	assert!(host.status().unwrap().contains("velix dev android"));
	host.receive(&update(APP));
	assert!(host.take_output().status);
	assert_eq!(host.status(), None);
}

/// 描画面がない間と背面では描かず、戻ったときに同じ画面を描き直す。
#[test]
fn restores_the_surface() {
	let mut app = App::new();

	app.host.take_output();
	app.host.set_surface(None);
	assert!(!app.host.take_output().frame);
	app.attach(false);
	assert!(app.host.take_output().frame);
	let before = app.shown.get();

	app.host.draw();
	assert_eq!(app.shown.get(), before + 1);
	assert!(!app.host.take_output().frame);

	app.host.lifecycle(Lifecycle::Background);
	assert!(!app.host.take_output().frame);
	app.host.draw();
	assert_eq!(app.shown.get(), before + 1);
	app.host.lifecycle(Lifecycle::Inactive);
	assert!(app.host.take_output().frame);
	assert_eq!(app.logs(), ["pause", "resume"]);
}

/// 表示に失敗したら作り直しを頼むが、直らなければ繰り返さない。
#[test]
fn recreates_a_broken_surface() {
	let mut app = App::new();
	let mut recreated = 0;

	for _ in 0..10 {
		app.attach(true);
		app.host.draw();
		recreated += i32::from(app.host.take_output().recreate_surface);
	}

	assert_eq!(recreated, 3);
	app.attach(false);
	app.host.draw();
	app.attach(true);
	app.host.draw();
	assert!(app.host.take_output().recreate_surface);
}

/// 触れるとキーボードが出て、日本語の変換と確定が入力欄に入る。
#[test]
fn types_japanese() {
	let mut app = App::new();
	let output = app.tap(20.0, 25.0);

	assert!(matches!(output.input, Some(Some(_))));
	app.host.ime(|ime, engine| ime.compose(engine, "にほん", 1));
	assert_eq!(app.host.take_output().selection, Some([3, 3, 0, 3]));
	app.host.ime(|ime, engine| ime.commit(engine, "日本", 1));
	let output = app.host.take_output();

	assert_eq!(output.selection, Some([2, 2, -1, -1]));
	assert!(!output.restart_input);
	assert_eq!(app.text(), "日本");
}

/// 確定済みの語を変換中に戻しても、Engine の文字は次の入力まで変わらない。
#[test]
fn recomposes_a_word() {
	let mut app = App::new();

	app.tap(20.0, 25.0);
	app.host.ime(|ime, engine| ime.commit(engine, "teh cat", 1));
	app.host.take_output();
	app.host.ime(|ime, engine| ime.set_region(engine, 0, 3));
	assert_eq!(app.host.take_output().selection, Some([7, 7, 0, 3]));
	app.host.ime(|ime, engine| ime.compose(engine, "the", 1));
	assert_eq!(app.text(), "the cat");
}

/// アプリが値を変えたときと、別の欄に移ったときだけ、IME を作り直す。
#[test]
fn restarts_the_ime_when_the_app_changes_text() {
	let mut app = App::new();

	app.tap(20.0, 25.0);
	app.host.ime(|ime, engine| ime.commit(engine, "a", 1));
	assert!(!app.host.take_output().restart_input);
	assert!(app.tap(20.0, 75.0).restart_input);
	assert_eq!(app.text(), "");
	// 触れた後に描いただけでは、もう作り直さない。
	app.host.draw();
	assert!(!app.host.take_output().restart_input);
}

/// ボタンに移るとキーボードを閉じる。
#[test]
fn closes_the_keyboard() {
	let mut app = App::new();

	app.tap(20.0, 25.0);
	let output = app.tap(20.0, 125.0);

	assert_eq!(output.input, Some(None));
	assert!(!output.show_keyboard);
}

/// 閉じられたキーボードは、同じ欄に触れると出し直す。
#[test]
fn reopens_the_keyboard() {
	let mut app = App::new();

	app.tap(20.0, 25.0);
	let output = app.tap(20.0, 25.0);

	assert_eq!(output.input, None);
	assert!(output.show_keyboard);
}

/// スクロールのように指を動かしてから離しても、閉じたキーボードを出さない。
#[test]
fn keeps_the_keyboard_closed_after_a_drag() {
	let mut app = App::new();

	app.tap(20.0, 25.0);

	// 元の位置に戻って離しても、触れただけとはみなさない。
	for (action, y) in [(0, 25.0), (2, 45.0), (2, 25.0), (1, 25.0)] {
		app.touch(action, 20.0, y);
	}

	let output = app.host.take_output();

	assert_eq!(output.input, None);
	assert!(!output.show_keyboard);
	assert!(app.tap(20.0, 25.0).show_keyboard);
}

/// 1本目を動かしている間に2本目が触れて離れても、閉じたキーボードを出さない。
#[test]
fn keeps_the_keyboard_closed_while_another_finger_drags() {
	let mut app = App::new();

	app.tap(20.0, 25.0);

	app.touch(0, 20.0, 25.0);
	app.touch(2, 20.0, 45.0);
	let both = [(0, 20.0, 45.0), (1, 30.0, 25.0)];

	app.fingers(5, 1, &both);
	app.fingers(6, 1, &both);

	assert!(!app.host.take_output().show_keyboard);
}

/// 欄に触れた指より後に別の指が触れても、欄の指を離すとキーボードを出し直す。
#[test]
fn reopens_the_keyboard_while_another_finger_rests() {
	let mut app = App::new();

	app.tap(20.0, 25.0);

	app.touch(0, 20.0, 25.0);
	let both = [(0, 20.0, 25.0), (1, 30.0, 300.0)];

	app.fingers(5, 1, &both);
	app.fingers(6, 0, &both);

	let output = app.host.take_output();

	assert_eq!(output.input, None);
	assert!(output.show_keyboard);
}

/// 支援技術が文字を設定するために編集を始めても、閉じたキーボードを出さない。
#[test]
fn keeps_the_keyboard_closed_when_accessibility_sets_text() {
	let mut app = App::new();

	app.tap(20.0, 25.0);

	assert!(app.host.start_editing(2));
	assert!(!app.host.take_output().show_keyboard);
}

/// 支援技術から編集中の欄を押しても、閉じたキーボードを出し直す。ボタンでは出さない。
#[test]
fn reopens_the_keyboard_for_accessibility() {
	let mut app = App::new();

	app.tap(20.0, 25.0);

	assert!(app.host.activate(2));
	let output = app.host.take_output();

	assert_eq!(output.input, None);
	assert!(output.show_keyboard);

	assert!(app.host.activate(4));
	assert!(!app.host.take_output().show_keyboard);
}

/// 物理キーボードの文字と編集の命令が、IME なしで働く。
#[test]
fn edits_with_a_hardware_keyboard() {
	let mut app = App::new();

	assert!(!app.key(29, 'a' as i32, 0));
	app.tap(20.0, 25.0);
	assert!(app.key(29, 'a' as i32, 0));
	assert!(app.key(30, 'b' as i32, 0));
	assert!(app.key(67, 0, 0));
	assert_eq!(app.text(), "a");
	assert!(app.key(29, 0, 0x1000));
	assert!(app.key(31, 0, 0x1000));
	assert!(app.key(50, 0, 0x1000));
	assert!(app.key(50, 0, 0x1000));
	assert_eq!(app.text(), "aa");
	assert_eq!(app.os.clipboard.borrow().as_deref(), Some("a"));
}

/// 戻る操作は、アプリが使ったときだけホストが何もしない。
#[test]
fn reports_unused_back() {
	let mut app = App::new();

	assert!(!app.host.go_back());
	app.host
		.receive(&update(&format!("globalThis.used = true;{APP}")));
	assert!(app.host.go_back());
	assert_eq!(app.logs(), ["back", "back"]);
}

/// 画面のキーボードの改行キーは、キーとしてアプリに届く。
#[test]
fn sends_enter() {
	let mut app = App::new();

	app.tap(20.0, 25.0);
	app.host.enter();
	assert_eq!(app.logs(), ["enter"]);
}

/// 画面が隠れただけではアプリに知らせず、足りないときだけ知らせる。
#[test]
fn distinguishes_memory_pressure() {
	let mut app = App::new();

	app.host.trim_memory(5);
	app.host.trim_memory(20);
	assert!(app.logs().is_empty());
	app.host.trim_memory(15);
	app.host.trim_memory(40);
	assert_eq!(app.logs(), ["memorywarning", "memorywarning"]);
}

/// 入力された値をアプリがそのまま書き戻しても、変換を続ける。違う値なら IME を作り直す。
#[test]
fn keeps_composing_when_the_app_echoes_the_value() {
	const ECHO: &str = "
const { commit, onEvent } = globalThis.__velix;
onEvent((id, type, payload) => {
	if (type === 'input') commit([['prop',id,'value', payload.value === 'x' ? 'X' : payload.value]]);
});
";
	let mut app = App::new();

	app.host.receive(&update(ECHO));
	app.tap(20.0, 25.0);
	app.host.ime(|ime, engine| ime.compose(engine, "に", 1));
	assert_eq!(app.host.text_state(), Some(("に".into(), [1, 1, 0, 1])));
	assert!(!app.host.take_output().restart_input);
	app.host.ime(|ime, engine| ime.commit(engine, "に", 1));
	assert!(!app.host.take_output().restart_input);
	app.host.edit(velix_engine::EditCommand::SelectAll);
	app.host.take_output();
	app.host.ime(|ime, engine| ime.compose(engine, "x", 1));
	assert_eq!(app.text(), "X");
	assert!(app.host.take_output().restart_input);
}
