//! ブラウザに任せる枠と、その前後の要素がホイールの移動を受け持つ条件を調べる。

use super::{SCROLLER, nested, wheel};
use ruvo_platform::Point;

const AT: Point = Point { x: 50.0, y: 50.0 };
const UP: Point = Point { x: 0.0, y: -1.0 };
const DOWN: Point = Point { x: 0.0, y: 1.0 };

/// 内側の縦移動を使い切っても、横移動と逆方向の縦移動は内側で受ける。
#[test]
fn wheel_at_the_inner_edge_defers_only_the_exhausted_direction() {
	let mut app = nested(
		&[
			"width:320px;height:210px;overflow:auto",
			"width:100px;height:260px;overflow:auto",
			"width:150px;height:310px",
		],
		"",
	);
	let page = app.engine.native_page().unwrap();

	assert_eq!(page.id, 2);
	app.engine.set_native_scroll(Some(page.id));
	assert!(!app.engine.native_wheel(AT, UP));
	assert!(app.engine.native_wheel(AT, DOWN));
	assert!(!app.engine.holds_scroll_at(AT, DOWN));

	assert!(wheel(&mut app, 0.0, 50.0));
	assert!(!app.engine.native_wheel(AT, DOWN));
	assert!(app.engine.native_wheel(AT, UP));
	assert!(app.engine.native_wheel(AT, Point { x: 1.0, y: 0.0 }));

	app.engine.set_native_scroll(None);
	assert!(app.engine.native_wheel(AT, DOWN));
}

/// 内側は横、ホストの枠とその祖先は縦に動く。先頭で余りを止める最初の枠を区別する。
#[test]
fn containment_checks_the_axis_and_the_first_boundary_even_above_the_host() {
	let styles = [
		SCROLLER,
		"width:100px;height:150px;overflow:auto",
		"width:80px;height:200px;overflow:auto",
		"width:130px;height:200px",
	];
	let left = Point { x: -1.0, y: 0.0 };

	for (css, holds_x, holds_y, uses_wheel_y) in [
		("#n4{overscroll-behavior:contain}", true, false, false),
		("#n2{overscroll-behavior-y:none}", false, true, true),
		("#n2,#n3{overscroll-behavior-y:contain}", false, true, false),
	] {
		let mut app = nested(&styles, css);

		app.engine.set_native_scroll(Some(3));
		assert_eq!(app.engine.holds_scroll_at(AT, left), holds_x, "{css}");
		assert_eq!(app.engine.native_wheel(AT, left), holds_x, "{css}");
		assert_eq!(app.engine.holds_scroll_at(AT, UP), holds_y, "{css}");
		assert_eq!(app.engine.native_wheel(AT, UP), uses_wheel_y, "{css}");

		app.engine.set_native_scroll(None);
		assert_eq!(app.engine.native_wheel(AT, UP), holds_y, "{css}");
	}
}
