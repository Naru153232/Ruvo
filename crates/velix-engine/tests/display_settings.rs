//! OSの文字サイズと高コントラストの設定が、画面とアプリに届くことを確認する。

mod common;

use common::{App, module};
use velix_platform::*;

/// 段落と入力欄を1つずつ置き、画面の値の変化を記録するアプリを作る。
fn app(css: &str) -> App {
	let mut app = App::new();
	let code = "const v = globalThis.__velix;
		v.commit([['create',1,'view'],['create',2,'text'],['text',3,'文字'],['insert',2,3,null],
			['create',4,'input'],['prop',4,'value','入力'],['insert',1,2,null],['insert',1,4,null],['root',1]]);
		v.onEvent((id, type, e) => {
			if (type === 'viewport') console.log(e.fontScale + ' ' + e.highContrast);
		});";

	app.update(vec![module("src/App.tsx", code)], css);
	assert_eq!(app.errors(), Vec::<String>::new());
	app
}

/// 画面の設定を変えて描く。
fn change(app: &mut App, change: impl FnOnce(&mut Viewport)) {
	let mut viewport = Viewport::new(400.0, 300.0, 1.0);

	change(&mut viewport);
	app.engine.handle(Event::Viewport(viewport));
	app.engine.frame();
}

/// 描いた文字の書式を、描く順に返す。
fn styles(app: &mut App) -> Vec<TextStyle> {
	let commands = &app.engine.frame().commands;
	let styles = commands.iter().filter_map(|command| match command {
		Command::Text(run) => Some(run.style.clone()),
		_ => None,
	});

	styles.collect()
}

/// 段落も入力欄も、起動中に変えた文字サイズの設定に従い、元にも戻る。
#[test]
fn text_follows_the_font_scale() {
	let mut app = app("text,input{font-size:20px;line-height:30px;letter-spacing:2px}");
	let sizes = |app: &mut App| -> Vec<_> {
		let styles = styles(app);

		styles
			.iter()
			.map(|s| (s.size, s.line_height, s.letter_spacing))
			.collect()
	};

	assert_eq!(sizes(&mut app), [(20.0, Some(30.0), 2.0); 2]);
	change(&mut app, |viewport| viewport.font_scale = 1.5);
	assert_eq!(sizes(&mut app), [(30.0, Some(45.0), 3.0); 2]);
	change(&mut app, |_| {});
	assert_eq!(sizes(&mut app), [(20.0, Some(30.0), 2.0); 2]);
}

/// `em` で書いた文字と余白には、設定を二重に掛けない。
#[test]
fn font_scale_is_applied_once() {
	let mut app = app("view{font-size:20px} text{font-size:0.5em;margin-left:2em}");

	change(&mut app, |viewport| viewport.font_scale = 2.0);
	assert_eq!(styles(&mut app)[0].size, 20.0);
	assert_eq!(app.engine.semantics()[0].bounds.x, 20.0);
}

/// ホストが壊れた倍率を渡しても、文字が消えたり計算が壊れたりしない。
#[test]
fn broken_font_scales_are_ignored() {
	let mut app = app("text,input{font-size:20px}");

	for scale in [0.0, -1.0, f32::NAN, f32::INFINITY] {
		change(&mut app, |viewport| viewport.font_scale = scale);
		assert_eq!(styles(&mut app)[0].size, 20.0, "{scale}");
	}
}

/// 高コントラストの設定で、CSSの条件が切り替わる。
#[test]
fn contrast_setting_selects_css() {
	let mut app = app("text{color:#777777}
		@media (prefers-contrast: more){text{color:#000000}}
		@media (prefers-contrast: no-preference){text{font-size:18px}}
		@media (prefers-contrast: less){text{font-size:50px}}");
	let shown = |app: &mut App| (styles(app)[0].color.to_rgba8()[0], styles(app)[0].size);

	assert_eq!(shown(&mut app), (0x77, 18.0));
	change(&mut app, |viewport| viewport.high_contrast = true);
	assert_eq!(shown(&mut app), (0, 16.0));
	assert_eq!(app.record.borrow().logs, ["1 true"]);
}
