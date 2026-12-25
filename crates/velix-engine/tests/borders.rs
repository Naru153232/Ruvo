//! 枠線、背景、輪郭と、`canvas` の線と文字の描画命令を確認する。
//! 期待する順番と形は、同じ指定を Chromium で表示した結果と合わせてある。

mod common;

use common::App;
use velix_platform::{Brush, Color, Command, PathSegment, Point, VectorPath};

const RED: Color = Color::rgba(1.0, 0.0, 0.0, 1.0);
const BLUE: Color = Color::rgba(0.0, 0.0, 1.0, 1.0);

/// 根の中に1つの要素と、その中の1つの要素を置いて、描画命令を返す。
fn commands(style: &str, inner: &str) -> Vec<Command> {
	let ops = format!(
		"['create',1,'view'],['root',1],['create',2,'view'],['prop',2,'style','{style}'],\
		['insert',1,2,null],['create',3,'view'],['prop',3,'style','{inner}'],['insert',2,3,null]"
	);

	App::with_ops(&ops, "view{flex:none}")
		.engine
		.frame()
		.commands
		.clone()
}

/// パスの命令の、色と形を返す。
fn paths(commands: &[Command]) -> Vec<(Color, &VectorPath)> {
	(commands.iter())
		.filter_map(|command| match command {
			Command::Path {
				path,
				brush: Brush::Solid(color),
				..
			} => Some((*color, &**path)),
			_ => None,
		})
		.collect()
}

/// 直線と曲線の終点を返す。
fn ends(path: &VectorPath) -> Vec<Point> {
	(path.0.iter())
		.filter_map(|segment| match *segment {
			PathSegment::Move(to) | PathSegment::Line(to) => Some(to),
			PathSegment::Quad(_, to) | PathSegment::Cubic(_, _, to) => Some(to),
			PathSegment::Close => None,
		})
		.collect()
}

/// 色の違う辺も角丸に沿い、同じ色で隣り合う3辺は1つにまとまる。
#[test]
fn sides_of_different_colors_follow_the_radius() {
	let commands = commands(
		"width:100px;height:100px;border-radius:50%;border:10px solid red;border-top-color:blue",
		"",
	);
	let paths = paths(&commands);

	assert_eq!(paths.len(), 2, "{paths:?}");
	assert_eq!((paths[0].0, paths[1].0), (BLUE, RED));

	// どの点も、外側か内側の円の上にある。上の辺は、斜め45度の線までで終わる。
	for (color, path) in paths {
		for at in ends(path) {
			let (x, y) = (at.x - 50.0, at.y - 50.0);
			let distance = x.hypot(y);

			assert!(
				(distance - 50.0).abs() < 0.01 || (distance - 40.0).abs() < 0.01,
				"{at:?}"
			);
			assert!(color != BLUE || y <= -x.abs() + 0.01, "{at:?}");
		}
	}
}

/// 太さのない辺の側の角は、隣の辺がすべて受け持つ。
#[test]
fn a_side_reaches_the_end_of_a_corner_without_a_neighbor() {
	let commands = commands(
		"width:100px;height:60px;border-radius:20px;border-style:solid;\
		border-width:8px 4px 0 0;border-color:red blue",
		"",
	);
	let paths = paths(&commands);
	let first = ends(paths[0].1)[0];

	assert_eq!(paths[0].0, RED);
	assert!(
		first.x.abs() < 0.01 && (first.y - 20.0).abs() < 0.01,
		"{first:?}"
	);
}

/// 角丸の不透明な枠線の下では背景を縮め、透ける枠線の下では縮めない。
#[test]
fn background_shrinks_under_an_opaque_round_border() {
	let width = |border: &str| {
		let style =
			format!("width:100px;height:60px;border-radius:9px;background:blue;border:{border}");

		commands(&style, "")
			.iter()
			.find_map(|command| match command {
				Command::Fill {
					shape,
					brush: Brush::Solid(BLUE),
				} => Some(shape.rect.width),
				_ => None,
			})
	};

	assert_eq!(width("4px solid red"), Some(96.0));
	assert_eq!(width("4px solid rgba(255,0,0,.5)"), Some(100.0));
}

/// 命令の中の、赤い輪と青い塗りの位置を返す。
fn ring_and_fill(commands: &[Command]) -> (usize, usize) {
	let ring = |command: &Command| matches!(command, Command::Ring { color: RED, .. });
	let fill = |command: &Command| {
		matches!(
			command,
			Command::Fill {
				brush: Brush::Solid(BLUE),
				..
			}
		)
	};

	(
		commands.iter().position(ring).unwrap(),
		commands.iter().position(fill).unwrap(),
	)
}

/// 輪郭は普通の子より手前で、位置を指定した子より奥に描く。自分の切り抜きは及ばない。
#[test]
fn outline_is_painted_after_the_content() {
	let style = "width:50px;height:50px;overflow:hidden;outline:4px solid red;outline-offset:-3px";
	let plain = commands(style, "width:90px;height:90px;background:blue");
	let (ring, fill) = ring_and_fill(&plain);

	assert!(ring > fill, "{plain:?}");

	let open = plain[..ring]
		.iter()
		.fold(0, |depth, command| match command {
			Command::PushClip(_) => depth + 1,
			Command::PopClip => depth - 1,
			_ => depth,
		});

	// 残るのは、画面いっぱいの根の切り抜きだけ。
	assert_eq!(open, 1, "{plain:?}");

	let raised = commands(
		style,
		"width:90px;height:90px;background:blue;position:relative",
	);
	let (ring, fill) = ring_and_fill(&raised);

	assert!(ring < fill, "{raised:?}");
}

/// ブロックの子の輪郭は、後に続く兄弟より手前に描く。flex の子では兄弟の奥になる。
#[test]
fn outline_covers_later_siblings_only_in_a_block() {
	let ops = "['create',1,'view'],['root',1],['create',2,'view'],['prop',2,'class','a'],\
		['insert',1,2,null],['create',3,'view'],['prop',3,'class','b'],['insert',1,3,null]";
	let css = ".a{height:20px;outline:4px solid red}.b{height:20px;background:blue}";

	for (display, covers) in [("block", true), ("flex", false)] {
		let css = format!("{css}:root{{display:{display};flex-direction:column}}");
		let mut app = App::with_ops(ops, &css);
		let commands = &app.engine.frame().commands;
		let (ring, fill) = ring_and_fill(commands);

		assert_eq!(ring > fill, covers, "{display}");
	}
}

/// `canvas` に1つの図形を描いた命令を返す。
fn drawn(item: &str) -> Vec<Command> {
	let ops = format!(
		"['create',1,'view'],['root',1],['create',2,'canvas'],\
		['prop',2,'style','width:200px;height:200px'],\
		['prop',2,'commands',JSON.stringify([{item}])],['insert',1,2,null]"
	);

	App::with_ops(&ops, "").engine.frame().commands.clone()
}

/// 中央と終わりにそろえる文字は、行ごとに位置に合わせる。
#[test]
fn canvas_text_aligns_each_line() {
	for (align, expected) in [
		("start", [(100.0, 0.0), (100.0, 20.0)]),
		("center", [(80.0, 0.0), (90.0, 20.0)]),
		("end", [(60.0, 0.0), (80.0, 20.0)]),
	] {
		let commands = drawn(&format!(
			"{{type:'text',x:100,y:0,text:'abcd\\nef',align:'{align}'}}"
		));
		let origins: Vec<(f32, f32)> = (commands.iter())
			.filter_map(|command| match command {
				Command::Text(run) => Some((run.origin.x, run.origin.y)),
				_ => None,
			})
			.collect();

		assert_eq!(origins, expected, "{align}");
	}
}

/// 四角形の線は、角の形を指定したときだけパスに沿って引く。
#[test]
fn canvas_rect_keeps_the_line_join() {
	for (join, is_stroke) in [("miter", false), ("round", true), ("bevel", true)] {
		let commands = drawn(&format!(
			"{{type:'rect',x:10,y:10,width:50,height:50,stroke:'red',lineWidth:10,join:'{join}'}}"
		));
		let strokes = (commands.iter()).any(|command| matches!(command, Command::Stroke { .. }));

		assert_eq!(strokes, is_stroke, "{join}: {commands:?}");
	}
}
