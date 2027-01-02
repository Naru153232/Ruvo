//! `Input` の React Native の属性が、編集とイベントに反映されることを確認する。

mod common;

use common::App;
use ruvo_engine::EditCommand;

/// 指定の属性の入力欄を置き、フォーカスする。届いたイベントの名前は `aria-label` に残さず記録する。
fn input(props: &str) -> App {
	let code = format!(
		"const v = globalThis.__ruvo;
		v.commit([['create',1,'view'],['create',2,'input'],{props}['create',3,'text'],['text',4,''],
			['insert',3,4,null],['insert',1,2,null],['insert',1,3,null],['root',1]]);
		let seen = '';
		v.onEvent((id, type) => {{
			if (id !== 2 || type === 'focus') return;
			seen += type + ';';
			v.commit([['setText',4,seen]]);
		}});"
	);
	let mut app = App::new();
	let css = "input{padding:0;border:none;height:20px;width:100px}";

	app.update(vec![common::module("src/App.tsx", &code)], css);
	app.click(1.0, 10.0);
	app
}

/// 文字と選択範囲を返す。
fn state(app: &App) -> (String, std::ops::Range<usize>) {
	let state = app.engine.text_input_state().unwrap();

	(state.text, state.selection)
}

/// `defaultValue` が最初の文字になり、`editable={false}` では変えられないことを確認する。
#[test]
fn default_value_and_editable() {
	let mut app = input("['prop',2,'defaultValue','abc'],['prop',2,'editable',false],");

	app.engine.replace_text(None, "x");
	assert_eq!(state(&app).0, "abc");
}

/// `selectTextOnFocus` はクリックでも全体を選び、`clearTextOnFocus` は文字を消すことを確認する。
#[test]
fn focus_selects_or_clears() {
	let app = input("['prop',2,'value','abc'],['prop',2,'selectTextOnFocus',true],");

	assert_eq!(state(&app).1, 0..3);

	let app = input("['prop',2,'value','abc'],['prop',2,'clearTextOnFocus',true],");

	assert_eq!(state(&app).0, "");
}

/// 確定キーで `submitediting` が届き、`blurAndSubmit` はフォーカスを外すことを確認する。
#[test]
fn enter_submits() {
	let mut app = input("['prop',2,'value','abc'],");

	app.key("Enter");
	assert!(
		app.texts().join("").contains("submitediting;"),
		"{:?}",
		app.texts()
	);
	assert!(app.engine.focused_input().is_some());

	let mut app = input("['prop',2,'submitBehavior','blurAndSubmit'],");

	app.key("Enter");
	assert!(
		app.texts()
			.join("")
			.contains("submitediting;endediting;blur;")
	);
	assert!(app.engine.focused_input().is_none());
}

/// `selection` で範囲を指定でき、変わると `selectionchange` が届くことを確認する。
#[test]
fn selection_is_set_and_reported() {
	let mut app = input("['prop',2,'value','abcdef'],['prop',2,'selection','1,3'],");

	app.engine.set_selection(2..4);
	assert_eq!(state(&app).1, 2..4);
	assert!(
		app.texts().join("").contains("selectionchange;"),
		"{:?}",
		app.texts()
	);
	assert!(!app.engine.edit(EditCommand::InsertNewline));
}

/// キャレットの点滅の速さを CSS の変数で変えられ、0 なら点けたままになる。
#[test]
fn caret_blink_follows_the_variable() {
	let shown = |style: &str, time: f64| {
		let mut app = input(&format!("['prop',2,'style','{style}'],"));

		// 欄の背景などを除き、キャレットの太さの四角形だけを数える。
		let carets = |app: &mut App| app.boxes().iter().filter(|rect| rect[2] < 3.0).count();

		app.advance(0.0);
		assert_eq!(carets(&mut app), 1, "{style}");
		app.advance(time);
		carets(&mut app)
	};

	assert_eq!(shown("", 100.0), 1);
	assert_eq!(shown("", 530.0), 0);
	assert_eq!(shown("--ruvo-caret-blink-duration:100ms", 100.0), 0);
	assert_eq!(shown("--ruvo-caret-blink-duration:0", 530.0), 1);
}
