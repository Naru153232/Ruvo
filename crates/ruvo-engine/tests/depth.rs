//! 奥行きのある変形の、投影、描く順番、当たり判定を確認する。期待する位置は CSS の仕様による。

mod common;

use common::App;
use ruvo_platform::{Command, Point, Projection};

/// 根の中に `a`、その中に `b` と `c` を置く。
const OPS: &str = "['create',1,'view'],['root',1],\
	['create',2,'view'],['prop',2,'class','a'],['insert',1,2,null],\
	['create',3,'view'],['prop',3,'class','b'],['insert',2,3,null],\
	['create',4,'view'],['prop',4,'class','c'],['insert',2,4,null]";
/// `b` は赤、`c` は青で、どちらも `a` と同じ 100×100 の位置に重ねる。
const BASE: &str = "view{flex:none} .a{width:100px;height:100px}\
	.b,.c{position:absolute;left:0;top:0;width:100px;height:100px}\
	.b{background:red} .c{background:blue}";

/// 塗った色の赤の成分と、塗ったときの変形を、描いた順に返す。
fn fills(css: &str) -> Vec<(f32, Projection)> {
	let mut app = App::with_ops(OPS, &format!("{BASE}{css}"));
	let mut last = None;
	let mut fills = Vec::new();

	for command in &app.engine.frame().commands {
		match command {
			Command::PushTransform(matrix) => last = Some((*matrix).into()),
			Command::PushProjection { matrix, .. } => last = Some(*matrix),
			Command::Fill {
				brush: ruvo_platform::Brush::Solid(color),
				..
			} => fills.push((color.r, last.expect("変形の中で塗る"))),
			_ => {}
		}
	}

	fills
}

/// 点を移した位置を、小数第1位までで返す。
fn moved(matrix: &Projection, x: f32, y: f32) -> (f32, f32) {
	let at = matrix.apply(Point { x, y }).expect("視点より奥にある");

	((at.x * 10.0).round() / 10.0, (at.y * 10.0).round() / 10.0)
}

/// `perspective` は親の中央から見た遠近を付け、関数の `perspective()` は自分だけに付ける。
#[test]
fn perspective_projects_children() {
	// 奥行き 100 を距離 200 から見ると2倍になる。
	let near = "transform:translateZ(100px)";
	let from_parent = fills(&format!(
		".a{{perspective:200px}} .b{{{near}}} .c{{display:none}}"
	));

	assert_eq!(moved(&from_parent[0].1, 0.0, 0.0), (-50.0, -50.0));
	assert_eq!(moved(&from_parent[0].1, 100.0, 50.0), (150.0, 50.0));

	let corner = fills(&format!(
		".a{{perspective:200px;perspective-origin:0 0}} .b{{{near}}} .c{{display:none}}"
	));

	assert_eq!(moved(&corner[0].1, 100.0, 50.0), (200.0, 100.0));

	let own = fills(
		".b{transform-origin:0 0;transform:perspective(100px) rotateY(-90deg) translateX(-100px)\
		rotateX(0deg)} .c{display:none}",
	);

	assert!(own[0].1.affine().is_none());
	assert_eq!(moved(&own[0].1, 40.0, 0.0), (0.0, 0.0));
}

/// 同じ空間の要素は、書かれた順でなく奥から順に描く。平らにまとめれば、書かれた順に戻る。
#[test]
fn planes_are_painted_from_the_back() {
	let near = ".b{transform:translateZ(10px)} .c{transform:translateZ(-10px)}";
	let order = |css: &str| -> Vec<f32> { fills(css).iter().map(|fill| fill.0).collect() };

	assert_eq!(order(near), [1.0, 0.0]);
	assert_eq!(
		order(&format!(".a{{transform-style:preserve-3d}} {near}")),
		[0.0, 1.0]
	);
	assert_eq!(
		order(&format!(
			".a{{transform-style:preserve-3d;overflow:hidden}} {near}"
		)),
		[1.0, 0.0]
	);
	// 裏から見れば、前後が入れ替わる。
	assert_eq!(
		order(&format!(
			".a{{transform-style:preserve-3d;transform:rotateY(180deg)}} {near}"
		)),
		[1.0, 0.0]
	);
}

/// 裏返したカードでは、表が消えて裏が見え、押したときも裏に当たる。
#[test]
fn cards_can_be_flipped() {
	let card = |turn: u32| {
		format!(
			".a{{transform-style:preserve-3d;transform:rotateY({turn}deg)}}\
			.b,.c{{backface-visibility:hidden}} .c{{transform:rotateY(180deg)}}"
		)
	};

	assert_eq!(fills(&card(0))[0].0, 1.0);
	assert_eq!(fills(&card(0)).len(), 1);
	assert_eq!(fills(&card(180))[0].0, 0.0);
	assert_eq!(fills(&card(180)).len(), 1);

	let mut app = App::with_ops(OPS, &format!("{BASE}{}", card(180)));
	let listen = "globalThis.__ruvo.onEvent((id, type) => {\
		if (type === 'click') console.log(String(id)) });";

	app.update(
		vec![common::module("src/App.tsx", listen)],
		&format!("{BASE}{}", card(180)),
	);
	app.click(20.0, 20.0);
	assert_eq!(app.record.borrow().logs, ["4"]);
}

/// 遠近の付いた要素の、投影した後の形の中だけに当たる。
#[test]
fn hits_follow_the_projection() {
	let css = format!(
		"{BASE}.a{{perspective:200px}} .c{{display:none}}\
		.b{{left:50px;top:50px;transform:translateZ(-200px)}}"
	);
	let mut app = App::with_ops(OPS, &css);
	let listen = "globalThis.__ruvo.onEvent((id, type) => {\
		if (type === 'click') console.log(String(id)) });";

	app.update(vec![common::module("src/App.tsx", listen)], &css);

	// 視点は (50, 50) の真上にあり、b は半分の大きさで (50, 50)〜(100, 100) に見える。
	for (x, y) in [(60.0, 60.0), (95.0, 95.0), (120.0, 120.0)] {
		app.click(x, y);
	}

	assert_eq!(app.record.borrow().logs, ["3", "3", "1"]);
}
