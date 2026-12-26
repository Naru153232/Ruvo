//! 背景の画像の読み取り、並べ方、読み込みを確認する。期待する位置は CSS の仕様による。

mod common;

use common::App;
use ruvo_platform::{Brush, Command, Event, Rect, Size};

/// 100×60 の要素に、`src/a.png` の背景を付ける。画像は 30×20 とする。
fn tiles(css: &str) -> Vec<Rect> {
	let ops = "['create',1,'view'],['root',1],['create',2,'view'],\
		['prop',2,'class','a'],['insert',1,2,null]";
	let mut app = App::with_ops(
		ops,
		&format!(
			".a{{flex:none;width:100px;height:60px;\
			background:url(\"ruvo-asset:src/a.png\") {css}}}"
		),
	);

	app.update_asset("src/a.png", b"one");
	app.engine.frame();

	let id = app.record.borrow().images.last().unwrap().0;

	assert!(images(&mut app).is_empty(), "読み込む前には描かない");
	app.engine.handle(Event::ImageLoaded {
		id,
		result: Ok(Size {
			width: 30.0,
			height: 20.0,
		}),
	});
	images(&mut app)
}

/// 描いた画像の位置を返す。
fn images(app: &mut App) -> Vec<Rect> {
	(app.engine.frame().commands.iter())
		.filter_map(|command| match command {
			Command::Image { rect, .. } => Some(*rect),
			_ => None,
		})
		.collect()
}

/// 位置と大きさから、画像を置く場所を決める。
#[test]
fn images_are_placed_and_sized() {
	for (css, expected) in [
		("no-repeat", [0.0, 0.0, 30.0, 20.0]),
		("no-repeat center", [35.0, 20.0, 30.0, 20.0]),
		("no-repeat right 10px bottom 5px", [60.0, 35.0, 30.0, 20.0]),
		("no-repeat bottom right", [70.0, 40.0, 30.0, 20.0]),
		("no-repeat 10px 25%", [10.0, 10.0, 30.0, 20.0]),
		("no-repeat 0 0 / 60px", [0.0, 0.0, 60.0, 40.0]),
		("no-repeat 0 0 / auto 50%", [0.0, 0.0, 45.0, 30.0]),
		("no-repeat center / contain", [5.0, 0.0, 90.0, 60.0]),
		("no-repeat center / cover", [0.0, -3.0, 100.0, 66.0]),
	] {
		let [x, y, width, height] = expected;

		assert_eq!(tiles(css), [Rect::new(x, y, width, height)], "{css}");
	}
}

/// 繰り返し方ごとに、並べる数と間隔を決める。
#[test]
fn images_repeat() {
	let columns = |css: &str| {
		let mut columns: Vec<_> = tiles(css).iter().map(|tile| (tile.x, tile.width)).collect();

		columns.dedup();
		columns
	};

	assert_eq!(tiles("").len(), 12);
	assert_eq!(tiles("center").len(), 15);
	assert_eq!(
		columns("repeat-x"),
		[(0.0, 30.0), (30.0, 30.0), (60.0, 30.0), (90.0, 30.0)]
	);
	assert_eq!(
		columns("space no-repeat"),
		[(0.0, 30.0), (35.0, 30.0), (70.0, 30.0)]
	);
	assert_eq!(
		columns("round no-repeat 0 0 / 40px"),
		[(0.0, 33.0), (33.0, 34.0), (67.0, 33.0)]
	);
}

/// 複数の画像を、後に書いたものから順に描く。
#[test]
fn layers_are_painted_from_the_back() {
	let ops = "['create',1,'view'],['root',1],['create',2,'view'],\
		['prop',2,'class','a'],['insert',1,2,null]";
	let css = ".a{flex:none;width:100px;height:50px;background:\
		linear-gradient(90deg, red 10px, blue 30px) no-repeat 0 0 / 50px 10px,\
		repeating-linear-gradient(red 0 5px, blue 5px 10px),\
		radial-gradient(20px 10px at 30px 10px, red, blue) white}";
	let mut app = App::with_ops(ops, css);
	let fills: Vec<_> = (app.engine.frame().commands.iter())
		.filter_map(|command| match command {
			Command::Fill { shape, brush } => Some((shape.rect, brush.clone())),
			_ => None,
		})
		.collect();
	let [_, (_, first), (_, second), (area, third)] = fills.as_slice() else {
		panic!("{fills:?}");
	};

	assert!(
		matches!(first, Brush::Radial { center, radii, .. }
			if (center.x, center.y, radii.width, radii.height) == (30.0, 10.0, 20.0, 10.0)),
		"{first:?}"
	);
	assert!(
		matches!(second, Brush::Linear { stops, .. } if stops.len() >= 20),
		"{second:?}"
	);
	assert_eq!(*area, Rect::new(0.0, 0.0, 50.0, 10.0));
	assert!(
		matches!(third, Brush::Linear { stops, .. }
			if stops.len() == 2 && (stops[0].0 - 0.2).abs() < 1e-4 && (stops[1].0 - 0.6).abs() < 1e-4),
		"{third:?}"
	);
}

/// 同じ指定先の画像は1つだけ読み込み、使う要素がなくなると手放す。
#[test]
fn unused_images_are_released() {
	let ops = "['create',1,'view'],['root',1],['create',2,'view'],['create',3,'view'],\
		['prop',2,'class','a'],['prop',3,'class','a'],\
		['insert',1,2,null],['insert',1,3,null]";
	let css = ".a{background-image:url(\"ruvo-asset:src/a.png\")}";
	let mut app = App::with_ops(ops, css);

	app.update_asset("src/a.png", b"one");
	app.engine.frame();
	assert_eq!(app.record.borrow().images.len(), 1);

	let id = app.record.borrow().images[0].0;

	app.update(Vec::new(), "view{color:red}");
	app.engine.frame();
	assert!(app.record.borrow().released_images.contains(&id));
}
