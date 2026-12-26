//! `Text`、`Input` の属性が、行数の制限と文字の大きさに反映されることを確認する。

mod common;

use common::App;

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
