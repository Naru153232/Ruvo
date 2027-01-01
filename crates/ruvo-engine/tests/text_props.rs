//! `Text`、`Input` の属性が、行数の制限と文字の大きさに反映されることを確認する。

mod common;

use common::App;
use ruvo_engine::EditCommand;
use ruvo_platform::{Brush, Command, Event, Viewport};

/// 幅100の枠に、長い文字を持つ `text` を置き、指定の属性を付ける。
fn text(props: &str) -> App {
	let ops = format!(
		"['create',1,'view'],['create',2,'text'],['text',3,'aaaa bbbb cccc dddd eeee ffff'],{props}
		['insert',2,3,null],['insert',1,2,null],['root',1]"
	);

	App::with_ops(
		&ops,
		"view{align-items:flex-start}text{width:100px;background:red}",
	)
}

/// `numberOfLines` で行数を止め、`0` と指定なしは止めないことを確認する。
#[test]
fn number_of_lines_limits_the_height() {
	let height = |props: &str| {
		let mut app = text(props);

		app.boxes()[0][3]
	};

	let free = height("");

	assert_eq!(height("['prop',2,'numberOfLines',0],"), free);
	assert_eq!(height("['prop',2,'numberOfLines',1],"), 20.0);
	assert!(free > 20.0);
}

/// 色の指定がなくても、隣り合う文字列の全体を標準色で選択できる。
#[test]
fn default_selection_covers_the_whole_paragraph() {
	let ops = "['create',1,'text'],['text',2,'前半 '],['text',3,'後半'],
		['insert',1,2,null],['insert',1,3,null],['root',1]";
	let mut app = App::with_ops(ops, "");

	app.engine.frame();
	app.engine.edit(EditCommand::SelectAll);
	let selected = app.engine.frame().commands.iter().any(|command| {
		matches!(command, Command::Fill { brush: Brush::Solid(color), .. }
			if color.b > color.r && color.a > 0.0)
	});

	assert!(selected);
	assert_eq!(
		app.boxes(),
		[[0.0, 0.0, 30.0, 20.0], [30.0, 0.0, 20.0, 20.0]]
	);
	assert_eq!(app.engine.selected_text().as_deref(), Some("前半 後半"));
}

/// 入れ子の `text` の `selectionColor` は、その部分の選択だけに使うことを確認する。
#[test]
fn nested_text_keeps_its_selection_color() {
	let ops = "['create',1,'view'],['create',2,'text'],['text',3,'aa '],['create',4,'text'],
		['prop',4,'selectionColor','#ff0000'],['text',5,'bb'],['insert',4,5,null],
		['insert',2,3,null],['insert',2,4,null],['insert',1,2,null],['root',1]";
	let mut app = App::with_ops(ops, "view{align-items:flex-start}");

	app.engine.frame();
	app.engine.edit(EditCommand::SelectAll);

	let red = app.engine.frame().commands.iter().any(|command| {
		matches!(command, Command::Fill { brush: Brush::Solid(color), .. }
			if color.r == 1.0 && color.g == 0.0)
	});

	assert!(red);
	// 前半は標準の色のまま。
	assert_eq!(app.boxes().len(), 2);
}

/// メモリ警告で幅の履歴を手放しても、現在の選択と元の幅に戻したときの折り返しが変わらない。
#[test]
fn resizing_after_memory_warning_keeps_wrapping_and_selection() {
	let ops = "['create',1,'view'],['create',2,'text'],['text',3,'aa bb cc dd ee ff'],
		['insert',2,3,null],['insert',1,2,null],['root',1]";
	let mut app = App::with_ops(ops, "");
	let resize = |app: &mut App, width| {
		app.engine
			.handle(Event::Viewport(Viewport::new(width, 300.0, 1.0)));
		(app.texts(), app.boxes(), app.engine.selected_text())
	};

	app.engine.frame();
	app.engine.edit(EditCommand::SelectAll);
	let narrow = resize(&mut app, 65.0);
	let wide = resize(&mut app, 300.0);

	assert!(narrow.0.len() > wide.0.len());
	assert_eq!(wide.2.as_deref(), Some("aa bb cc dd ee ff"));
	app.engine.handle(Event::MemoryWarning);
	assert_eq!(resize(&mut app, 300.0), wide);
	assert_eq!(resize(&mut app, 65.0), narrow);
}

/// `allowFontScaling={false}` は、1 未満の OS の倍率も反映しないことを確認する。
#[test]
fn disabled_font_scaling_ignores_small_scales() {
	let width = |props: &str, scale: f32| {
		let ops = format!(
			"['create',1,'view'],['create',2,'text'],['text',3,'aaaa'],{props}
			['insert',2,3,null],['insert',1,2,null],['root',1]"
		);
		let mut app = App::with_ops(&ops, "view{align-items:flex-start}text{background:red}");
		let mut viewport = Viewport::new(400.0, 300.0, 1.0);

		viewport.font_scale = scale;
		app.engine.handle(Event::Viewport(viewport));
		app.engine
			.frame()
			.commands
			.iter()
			.find_map(|command| match command {
				Command::Text(run) => Some(run.style.size),
				_ => None,
			})
	};

	let fixed = "['prop',2,'allowFontScaling',false],";

	assert_eq!(width(fixed, 0.5), width("", 1.0));
}
