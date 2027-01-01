//! スクロールできる範囲、`position: sticky` の位置、切り抜きと角丸の当たり判定を確認する。
//! 期待する値は、同じ指定を Chromium で表示した結果と合わせてある。

mod common;
#[path = "scroll_range/native.rs"]
mod native;

use common::App;
use ruvo_platform::{Event, PointerKind, PointerPhase, WheelEvent};

/// 入れ子の要素を1列に並べた画面を作る。番号は、外側から 2、3、… と付ける。
fn nested(styles: &[&str], css: &str) -> App {
	let mut ops = "['create',1,'view'],['root',1]".to_owned();

	for (index, style) in styles.iter().enumerate() {
		let (id, parent) = (index + 2, index + 1);

		ops += &format!(
			",['create',{id},'view'],['prop',{id},'id','n{id}'],\
			['prop',{id},'style','flex:none;{style}'],['insert',{parent},{id},null]"
		);
	}

	App::with_ops(&ops, css)
}

/// (50, 50) の上でホイールを回す。動いたら `true`。
fn wheel(app: &mut App, delta_x: f32, delta_y: f32) -> bool {
	let moved = app.engine.handle(Event::Wheel(WheelEvent {
		x: 50.0,
		y: 50.0,
		delta_x,
		delta_y,
	}));

	app.engine.frame();
	moved
}

/// 1px ずつ動かして、右と下へスクロールできる量を調べる。
fn range(app: &mut App) -> [usize; 2] {
	let count = |app: &mut App, x, y| (0..500).take_while(|_| wheel(app, x, y)).count();

	[count(app, 1.0, 0.0), count(app, 0.0, 1.0)]
}

const SCROLLER: &str = "position:relative;width:100px;height:100px;overflow:auto";

/// 余白、はみ出した孫、並びから外れた要素、変形を、ブラウザーと同じように数える。
#[test]
fn scroll_ranges_match_browsers() {
	let padded = format!("{SCROLLER};padding:3px 9px 7px 5px");
	let large = "width:120px;height:120px";

	for (scroller, inner, expected) in [
		// 自分の余白は、ずらす前の位置にだけ足す。
		(
			&*padded,
			&["width:80px;height:80px;position:relative;left:20px;top:20px"][..],
			[5, 3],
		),
		(
			&padded,
			&[&*format!("{large};margin:0 4px 6px 0")],
			[38, 36],
		),
		(
			&padded,
			&[&*format!("{large};margin:0 -4px -6px 0")],
			[30, 24],
		),
		// 孫のはみ出しに、孫と途中の要素の余白は足さない。
		(
			SCROLLER,
			&[
				"width:50px;height:50px;padding:30px",
				"width:90px;height:90px;margin:0 8px 8px 0",
			],
			[20, 20],
		),
		(
			SCROLLER,
			&[
				"width:50px;height:50px;position:absolute;left:10px;top:10px",
				"width:130px;height:130px",
			],
			[40, 40],
		),
		(
			SCROLLER,
			&[
				"width:50px;height:50px;overflow:hidden",
				"width:130px;height:130px",
			],
			[0, 0],
		),
		(
			SCROLLER,
			&["width:80px;height:80px;transform:scale(2);transform-origin:0 0"],
			[60, 60],
		),
		(
			SCROLLER,
			&["width:80px;height:80px;position:absolute;right:120px;top:90px"],
			[0, 0],
		),
	] {
		let mut app = nested(&[&[scroller], inner].concat(), "");

		assert_eq!(range(&mut app), expected, "{inner:?}");
	}
}

/// 変形だけが変わったときも範囲を求め直し、行き過ぎた位置を戻す。
#[test]
fn transforms_update_the_scroll_range() {
	let mut app = nested(
		&[
			SCROLLER,
			"width:80px;height:80px;transform-origin:0 0;background:red",
		],
		"#n3{transform:scale(2)} #n2:hover #n3{transform:none}",
	);

	assert_eq!(range(&mut app), [60, 60]);

	app.pointer(PointerKind::Mouse, PointerPhase::Move, 50.0, 50.0);
	assert_eq!(app.boxes(), [[0.0, 0.0, 80.0, 80.0]]);
	assert_eq!(range(&mut app), [0, 0]);
}

/// 根の最初の子をスクロールする要素にして、`inner` の要素を並べ、印の付いた箱の位置を返す。
fn stuck(scroller: &str, inner: &str, scroll: f32) -> [f32; 2] {
	let ops = format!(
		"['create',1,'view'],['root',1],['create',2,'view'],['insert',1,2,null],\
		['prop',2,'style','flex:none;width:100px;height:100px;overflow:auto;{scroller}'],{inner}"
	);
	let mut app = App::with_ops(&ops, "");

	wheel(&mut app, 0.0, scroll);

	let boxes = app.boxes();
	let mark = boxes.iter().find(|rect| rect[2] == 60.0).expect("印の箱");

	[mark[0], mark[1]]
}

/// `sticky` は、スクロールする要素の余白の内側に貼り付き、自分の余白が親の中に収まる所まで動く。
#[test]
fn sticky_respects_paddings_and_margins() {
	let mark = "width:60px;height:20px;background:red;position:sticky";
	let direct = format!(
		"['create',3,'view'],['prop',3,'style','flex:none;height:20px'],['insert',2,3,null],\
		['create',4,'view'],['prop',4,'style','flex:none;{mark};top:3px;margin:5px 0'],\
		['insert',2,4,null],['create',5,'button'],\
		['prop',5,'style','flex:none;height:200px'],['insert',2,5,null]"
	);
	let framed = "border:4px solid black;padding:10px";

	assert_eq!(stuck(framed, &direct, 0.0), [14.0, 39.0]);
	assert_eq!(stuck(framed, &direct, 40.0), [14.0, 17.0]);
	assert_eq!(stuck(framed, &direct, 400.0), [14.0, 17.0]);

	let boxed = format!(
		"['create',3,'view'],\
		['prop',3,'style','flex:none;height:120px;border:2px solid black;padding:3px'],\
		['insert',2,3,null],['create',4,'view'],\
		['prop',4,'style','flex:none;{mark};top:0;margin:5px 0 8px'],['insert',3,4,null],\
		['create',5,'button'],['prop',5,'style','flex:none;height:200px'],['insert',2,5,null]"
	);

	assert_eq!(stuck("", &boxed, 0.0), [5.0, 10.0]);
	assert_eq!(stuck("", &boxed, 60.0), [5.0, 0.0]);
	assert_eq!(stuck("", &boxed, 95.0), [5.0, -8.0]);
}

/// 切り抜く要素の枠線の上と、丸めた角の外では、見えていない要素に当たらない。
#[test]
fn hidden_parts_do_not_receive_the_pointer() {
	let hovers = |outer: &str, inner: &str, id: usize, x: f32, y: f32| {
		let css = format!("#n{id}:hover{{background:red}}");
		let mut app = nested(&[outer, inner], &css);

		app.pointer(PointerKind::Mouse, PointerPhase::Move, x, y);
		!app.boxes().is_empty()
	};
	let clip = "width:80px;height:80px;overflow:hidden";
	let bordered = format!("{clip};border:10px solid transparent");
	let shifted = "width:80px;height:80px;position:relative;left:-10px;top:-10px";

	assert!(!hovers(&bordered, shifted, 3, 5.0, 40.0));
	assert!(hovers(&bordered, shifted, 3, 15.0, 40.0));
	assert!(hovers(&bordered, shifted, 2, 5.0, 40.0));

	let round = format!("{clip};border-radius:50%");

	assert!(!hovers(&round, "", 2, 5.0, 5.0));
	assert!(hovers(&round, "", 2, 40.0, 2.0));
	assert!(!hovers(&round, "width:80px;height:80px", 3, 5.0, 5.0));
	assert!(hovers(&round, "width:80px;height:80px", 3, 40.0, 40.0));
}

/// 逆向きに並べた要素は、終わりの端から始まり、左と上へスクロールできる。
#[test]
fn reversed_flows_scroll_toward_their_overflow() {
	let content = "width:130px;height:140px;background:red";

	for (style, left, up) in [
		("flex-direction:column-reverse", false, true),
		("flex-direction:row-reverse", true, false),
		("flex-direction:row;flex-wrap:wrap-reverse", false, true),
		("direction:rtl", true, false),
		("direction:rtl;flex-direction:row-reverse", false, false),
	] {
		let mut app = nested(&[&format!("{SCROLLER};{style}"), content], "");
		let start = [
			if left { -30.0 } else { 0.0 },
			if up { -40.0 } else { 0.0 },
			130.0,
			140.0,
		];

		assert_eq!(app.boxes(), [start], "{style}");

		// 始まりより手前へは動かない。
		assert!(
			!wheel(&mut app, if left { 9.0 } else { -9.0 }, 0.0),
			"{style}"
		);
		assert!(
			!wheel(&mut app, 0.0, if up { 9.0 } else { -9.0 }),
			"{style}"
		);

		wheel(&mut app, if left { -999.0 } else { 999.0 }, 0.0);
		wheel(&mut app, 0.0, if up { -999.0 } else { 999.0 });

		let end = [
			if left { 0.0 } else { -30.0 },
			if up { 0.0 } else { -40.0 },
			130.0,
			140.0,
		];

		assert_eq!(app.boxes(), [end], "{style}");
	}
}

/// 下から積む一覧は、中身が増えても最新の行を見せ続け、減ったら行き過ぎた位置を戻す。
#[test]
fn bottom_anchored_lists_keep_their_position() {
	let list = format!("{SCROLLER};flex-direction:column-reverse");
	let mut app = nested(
		&[&list, "width:60px;height:180px;background:red"],
		"#n2:hover #n3{height:120px !important}",
	);

	assert_eq!(app.boxes(), [[0.0, -80.0, 60.0, 180.0]]);
	wheel(&mut app, 0.0, -70.0);
	assert_eq!(app.boxes(), [[0.0, -10.0, 60.0, 180.0]]);

	app.pointer(PointerKind::Mouse, PointerPhase::Move, 50.0, 50.0);
	assert_eq!(app.boxes(), [[0.0, 0.0, 60.0, 120.0]]);
}

/// 見えている行より始まり側の行の大きさが変わっても、見えている行は動かない。
#[test]
fn anchored_rows_stay_in_place_in_every_direction() {
	for (axis, style, sign) in [
		("y", "flex-direction:column", 1.0),
		("y", "flex-direction:column-reverse", -1.0),
		("x", "flex-direction:row", 1.0),
		("x", "flex-direction:row-reverse", -1.0),
		("x", "flex-direction:row;direction:rtl", -1.0),
	] {
		let mut ops = format!(
			"['create',1,'view'],['root',1],['create',2,'view'],['insert',1,2,null],\
			['prop',2,'id','list'],['prop',2,'data-ruvo-anchor','{axis}'],\
			['prop',2,'style','flex:none;{SCROLLER};{style}']"
		);

		for id in 3..20 {
			let color = if id == 8 { ";background:red" } else { "" };

			ops += &format!(
				",['create',{id},'view'],['insert',2,{id},null],['prop',{id},'id','n{id}'],\
				['prop',{id},'data-ruvo-measure',true],\
				['prop',{id},'style','flex:none;width:40px;height:40px{color}']"
			);
		}

		let css = "#list:hover #n3{width:90px !important;height:90px !important}";
		let mut app = App::with_ops(&ops, css);
		let delta = 200.0 * sign;

		wheel(
			&mut app,
			if axis == "x" { delta } else { 0.0 },
			if axis == "y" { delta } else { 0.0 },
		);

		let before = app.boxes();

		assert_eq!(before.len(), 1, "{style}");
		app.pointer(PointerKind::Mouse, PointerPhase::Move, 50.0, 50.0);
		assert_eq!(app.boxes(), before, "{style}");
	}
}

/// 重ねた部品の上の操作は、後ろの画面をスクロールしない。
#[test]
fn modals_do_not_scroll_what_is_behind() {
	let ops = "['create',1,'view'],['root',1],['prop',1,'style','height:100%;overflow:auto'],\
		['create',2,'view'],['prop',2,'style','position:fixed;top:0;left:0;width:100px;height:100px'],\
		['insert',1,2,null],['create',3,'view'],['prop',3,'style','flex:none;height:3000px'],\
		['insert',1,3,null]";
	let mut behind = App::with_ops(ops, "");

	assert!(wheel(&mut behind, 0.0, 10.0));

	let mut held = App::with_ops(&format!("{ops},['prop',2,'data-ruvo-modal',true]"), "");

	assert!(!wheel(&mut held, 0.0, 10.0));
}

/// `display: none` で隠した画面は、表示し直しても、スクロールした位置のまま。
#[test]
fn hidden_content_keeps_its_scroll_position() {
	let code = "globalThis.__ruvo.commit([['create',1,'view'],['root',1],['create',2,'view'],['insert',1,2,null],\
		['create',3,'view'],['prop',3,'style','width:100px;height:100px;overflow:auto'],['insert',2,3,null],\
		['create',4,'view'],['prop',4,'style','flex:none;height:500px;background:#000'],['insert',3,4,null],\
		['create',5,'button'],['prop',5,'style','position:absolute;top:0;left:200px;width:50px;height:50px'],['insert',1,5,null]]);\
		let hidden = false;\
		globalThis.__ruvo.onEvent((id,type)=>{ if(id===5&&type==='click'){ hidden = !hidden; globalThis.__ruvo.commit([['prop',2,'style',hidden?'display:none':'']]); } });";
	let mut app = App::new();

	app.update(vec![common::module("src/App.tsx", code)], "");
	wheel(&mut app, 0.0, 60.0);

	// 中身の四角形だけを見る。ボタンの背景は除く。
	let content = |app: &mut App| -> Vec<[f32; 4]> {
		app.boxes()
			.into_iter()
			.filter(|rect| rect[3] == 500.0)
			.collect()
	};
	let scrolled = content(&mut app);

	app.click(210.0, 10.0);
	assert!(content(&mut app).is_empty());
	app.click(210.0, 10.0);
	assert_eq!(content(&mut app), scrolled);
}

/// 色だけの変化と違い、変形は再配置なしでも各時刻のスクロール範囲に反映する。
#[test]
fn animated_transforms_extend_and_shrink_the_scroll_range() {
	let mut app = nested(
		&[
			SCROLLER,
			"width:80px;height:80px;transform-origin:0 0;background:red",
		],
		"@keyframes grow {from{transform:scale(1)}to{transform:scale(2)}}
		#n3{animation:grow 1s linear 2 alternate both}",
	);

	assert!(!wheel(&mut app, 0.0, 1.0));
	app.advance(500.0);
	assert!(wheel(&mut app, 0.0, 20.0));
	assert!(!wheel(&mut app, 0.0, 1.0));
	app.advance(500.0);
	assert!(wheel(&mut app, 0.0, 40.0));
	assert!(!wheel(&mut app, 0.0, 1.0));
	app.advance(1000.0);
	assert!(!wheel(&mut app, 0.0, -1.0));
}
