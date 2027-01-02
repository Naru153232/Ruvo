//! SDK の部品が使う既定のクラスについて、置かれた位置を確認する。

mod common;

use common::App;
use ruvo_platform::{Command, Event, Insets, Transform, Viewport, WheelEvent};

/// 根の下に `class` を持つ要素を順に置き、色の付いた要素の位置を返す。
fn place(root: &str, children: &[&str], css: &str) -> Vec<[f32; 4]> {
	let mut ops = format!("['create',1,'view'],['prop',1,'class','{root}'],['root',1]");

	for (index, class) in children.iter().enumerate() {
		let id = index + 2;

		ops += &format!(
			",['create',{id},'view'],['prop',{id},'class','{class}'],['insert',1,{id},null]"
		);
	}

	App::with_ops(&ops, &format!(".item{{background:red;flex-shrink:0}}{css}")).boxes()
}

/// Row は横に並べ、Spacer は残りの幅を使う。
#[test]
fn row_and_spacer() {
	let css = ".item{width:50px;height:20px}";
	let boxes = place("ruvo-row", &["item", "ruvo-spacer", "item"], css);

	assert_eq!(boxes, [[0.0, 0.0, 50.0, 20.0], [350.0, 0.0, 50.0, 20.0]]);
}

/// Divider は並びの向きに直交する 1px の線になる。
#[test]
fn divider_follows_the_direction() {
	// 根の要素は画面全体の高さになる。
	let column = place("", &["ruvo-divider"], "");

	assert_eq!(column, [[0.0, 0.0, 400.0, 1.0]]);
	let row = place("ruvo-row", &["ruvo-divider"], "");

	assert_eq!(row, [[0.0, 0.0, 1.0, 300.0]]);
}

/// ScrollView の子は縮まず、横向きにもできる。
#[test]
fn scroll_view_keeps_child_sizes() {
	let ops = "['create',1,'view'],['prop',1,'class','ruvo-scroll-view root'],['root',1],\
		['create',2,'view'],['prop',2,'class','a'],['insert',1,2,null],\
		['create',3,'view'],['prop',3,'class','a'],['insert',1,3,null]";
	let css = ".root{height:100px}.a{height:80px;width:300px;background:red}";
	let column = App::with_ops(ops, css).boxes();

	assert_eq!([column[0][3], column[1][1]], [80.0, 80.0]);
	let row = ops.replace(
		"ruvo-scroll-view root",
		"ruvo-scroll-view ruvo-horizontal root",
	);
	let row = App::with_ops(&row, css).boxes();

	assert_eq!([row[0][2], row[1][0]], [300.0, 300.0]);
}

/// Container は最大幅を超えず、左右の中央に置く。
#[test]
fn container_is_centered() {
	let css = ".ruvo-container{max-width:100px;height:20px;background:red}";
	let boxes = place("", &["ruvo-container"], css);

	assert_eq!(boxes, [[150.0, 0.0, 100.0, 20.0]]);
}

/// 安全領域 40/10/30/5 と、高さ `keyboard` のキーボードがある画面に置く。
fn on_phone(ops: &str, css: &str, keyboard: f32) -> App {
	let mut app = App::with_ops(ops, css);
	let mut viewport = Viewport::new(400.0, 300.0, 1.0);

	viewport.safe_area = Insets {
		top: 40.0,
		right: 10.0,
		bottom: 30.0,
		left: 5.0,
	};
	viewport.keyboard_height = keyboard;
	app.engine.handle(Event::Viewport(viewport));
	app
}

const SAFE: &str = "ruvo-safe-area ruvo-safe-top ruvo-safe-right ruvo-safe-bottom \
	ruvo-safe-left";

/// `SAFE` の下に、残りを埋める子を1つ置く。
fn safe_screen(class: &str) -> String {
	format!(
		"['create',1,'view'],['prop',1,'class','{class}'],['root',1],\
		['create',2,'view'],['prop',2,'class','a'],['insert',1,2,null]"
	)
}

const FILL: &str = ".a{flex-grow:1;background:red}";

/// 中身は切り欠きなどを避け、背景は画面の端まで塗る。CSS の一括指定でも崩れない。
#[test]
fn safe_area_view_insets_content_only() {
	let css = format!("*{{margin:0;padding:0;border:0}}.ruvo-safe-area{{background:blue}}{FILL}");
	// 根の背景は画面の背景色になるので、塗る範囲は子の SafeAreaView で確かめる。
	let ops = format!(
		"['create',1,'view'],['root',1],\
		['create',2,'view'],['prop',2,'class','{SAFE}'],['insert',1,2,null],\
		['create',3,'view'],['prop',3,'class','a'],['insert',2,3,null]"
	);
	let boxes = on_phone(&ops, &css, 0.0).boxes();

	assert_eq!(boxes, [[0.0, 0.0, 400.0, 300.0], [5.0, 40.0, 385.0, 230.0]]);
}

/// アプリの余白は、避ける幅に足される。
#[test]
fn safe_area_view_adds_app_padding() {
	let css = format!(".ruvo-safe-area{{padding:10px}}{FILL}");
	let boxes = on_phone(&safe_screen(SAFE), &css, 0.0).boxes();

	assert_eq!(boxes, [[15.0, 50.0, 365.0, 210.0]]);
}

/// 選んだ辺だけを避け、安全領域がなければ何も足さない。
#[test]
fn safe_area_view_edges() {
	let ops = safe_screen("ruvo-safe-area ruvo-safe-top");
	let boxes = on_phone(&ops, FILL, 0.0).boxes();

	assert_eq!(boxes, [[0.0, 40.0, 400.0, 260.0]]);

	let plain = App::with_ops(&safe_screen(SAFE), FILL).boxes();

	assert_eq!(plain, [[0.0, 0.0, 400.0, 300.0]]);
}

/// キーボードが出ると下端はその高さになり、根は余分にスクロールしない。
#[test]
fn safe_area_view_avoids_the_keyboard_once() {
	let mut app = on_phone(&safe_screen(SAFE), FILL, 150.0);

	assert_eq!(app.boxes(), [[5.0, 40.0, 385.0, 110.0]]);

	app.engine.handle(Event::Wheel(WheelEvent {
		x: 100.0,
		y: 100.0,
		delta_x: 0.0,
		delta_y: 200.0,
	}));

	assert_eq!(app.boxes(), [[5.0, 40.0, 385.0, 110.0]]);
}

/// 入れ子にしても、同じ辺の幅を二重に空けない。
#[test]
fn nested_safe_area_views_do_not_double() {
	let ops = format!(
		"['create',1,'view'],['prop',1,'class','{SAFE}'],['root',1],\
		['create',2,'view'],['prop',2,'class','{SAFE} a'],['insert',1,2,null],\
		['create',3,'view'],['prop',3,'class','b'],['insert',2,3,null]"
	);
	let css = ".a{flex-grow:1}.b{flex-grow:1;background:red}";
	let boxes = on_phone(&ops, css, 0.0).boxes();

	assert_eq!(boxes, [[5.0, 40.0, 385.0, 230.0]]);
}

/// 中央寄せの親の中でも Divider は線の長さを保つ。
#[test]
fn divider_stays_visible_when_centered() {
	let css = ".root{align-items:center;justify-content:center}";

	assert_eq!(place("root", &["ruvo-divider"], css)[0][2..], [400.0, 1.0]);
	assert_eq!(
		place("ruvo-row root", &["ruvo-divider"], css)[0][2..],
		[1.0, 300.0]
	);
}

/// Spinner は既定のキーフレームで回り続ける。
#[test]
fn spinner_requests_frames() {
	let ops = "['create',1,'view'],['prop',1,'class','ruvo-spinner'],['root',1]";
	let mut app = App::with_ops(ops, "");

	app.record.borrow_mut().frame_requested = false;
	app.advance(100.0);

	assert!(app.record.borrow().frame_requested);
	assert_eq!(app.record.borrow().logs, Vec::<String>::new());
}

/// OS の部品が回す Spinner は、アプリが回る速さを変えても Ruvo では回さない。
#[test]
fn still_spinner_ignores_the_base_animation() {
	let ops = "['create',1,'view'],['prop',1,'class','ruvo-spinner ruvo-spinner-still'],['root',1]";

	for (css, moves) in [
		(
			".ruvo-spinner{animation:ruvo-spin 2s linear infinite}",
			false,
		),
		(
			".ruvo-spinner-still{animation:ruvo-spin 2s linear infinite !important}",
			true,
		),
	] {
		let mut app = App::with_ops(ops, css);

		app.record.borrow_mut().frame_requested = false;
		app.advance(100.0);
		assert_eq!(app.record.borrow().frame_requested, moves, "{css}");
	}
}

/// KeyboardAvoidingView は、キーボードの高さだけ下を空ける。
#[test]
fn keyboard_avoiding_view_leaves_the_keyboard_height() {
	let boxes = on_phone(&safe_screen("ruvo-keyboard-avoiding"), FILL, 150.0).boxes();

	assert_eq!(boxes, [[0.0, 0.0, 400.0, 150.0]]);
}

/// `position` は大きさを変えずに上へ動かし、足す長さは下の余白に加える。
#[test]
fn keyboard_avoiding_view_lifts_and_adds_an_offset() {
	// 根の枠は画面いっぱいに置くので、子で確かめる。
	let ops = "['create',1,'view'],['root',1],\
		['create',2,'view'],['prop',2,'class','ruvo-keyboard-lifting a'],['insert',1,2,null]";
	let mut app = on_phone(ops, FILL, 150.0);
	let lifted = app
		.engine
		.frame()
		.commands
		.iter()
		.find_map(|command| match command {
			Command::PushTransform(Transform(matrix)) => Some(matrix[5]),
			_ => None,
		});

	assert_eq!(lifted, Some(-150.0));

	let ops = "['create',1,'view'],['prop',1,'class','ruvo-keyboard-avoiding'],['root',1],\
		['prop',1,'style','--ruvo-keyboard-space: 170px'],\
		['create',2,'view'],['prop',2,'class','a'],['insert',1,2,null]";

	assert_eq!(
		on_phone(ops, FILL, 150.0).boxes(),
		[[0.0, 0.0, 400.0, 130.0]]
	);
}

/// OS のガラスがあるホストでは、ガラスの中身を手前の面に分け、ガラス自体は塗らない。
#[test]
fn native_glass_moves_the_content_to_the_top_layer() {
	let ops = "['create',1,'view'],['root',1],\
		['create',2,'view'],['prop',2,'class','g'],['prop',2,'data-glass','regular'],\
		['insert',1,2,null],\
		['create',3,'view'],['prop',3,'class','a'],['insert',2,3,null]";
	let css = ".g{height:100px;background:blue}.a{height:50px;background:red}";
	let code = format!("globalThis.__ruvo.commit([{ops}]);");
	let mut app = App::new();

	app.record.borrow_mut().glass = true;
	app.update(vec![common::module("src/App.tsx", &code)], css);

	let fills = |commands: &[Command]| {
		commands
			.iter()
			.filter(|command| matches!(command, Command::Fill { .. }))
			.count()
	};
	let top = fills(&app.engine.glass_layer().expect("手前の面").commands);
	let main = fills(&app.engine.frame().commands);

	// 子の赤だけが手前の面に残り、ガラスの青は塗らない。
	assert_eq!((main, top), (0, 1));

	let plain = App::with_ops(ops, css);

	assert!(plain.engine.glass_layer().is_none());
}

/// 後のガラスの背景は、下の面に残る。重なるガラスは Ruvo が描く。
#[test]
fn a_later_glass_keeps_its_background_below() {
	let ops = "['create',1,'view'],['root',1],\
		['create',2,'view'],['prop',2,'class','g'],['prop',2,'data-glass','regular'],\
		['insert',1,2,null],\
		['create',3,'view'],['prop',3,'class','card'],['insert',1,3,null],\
		['create',4,'view'],['prop',4,'class','g'],['prop',4,'data-glass','regular'],\
		['insert',3,4,null],\
		['create',5,'view'],['prop',5,'class','a'],['insert',4,5,null]";
	let css = ".g{height:60px}.card{background:blue}.a{height:20px;background:red}";
	let code = format!("globalThis.__ruvo.commit([{ops}]);");
	let mut app = App::new();

	app.record.borrow_mut().glass = true;
	app.update(vec![common::module("src/App.tsx", &code)], css);

	let fills = |commands: &[Command]| {
		commands
			.iter()
			.filter(|command| matches!(command, Command::Fill { .. }))
			.count()
	};
	let top = fills(&app.engine.glass_layer().expect("手前の面").commands);
	let main = fills(&app.engine.frame().commands);

	assert_eq!((main, top), (1, 1));
}

/// BottomSheet の面は下端に付き、中身の高さになる。後ろを操作できる形では、背景を塗らない。
#[test]
fn bottom_sheet_sits_at_the_bottom() {
	let ops = "['create',1,'view'],['root',1],\
		['create',2,'view'],['prop',2,'class','ruvo-overlay ruvo-bottom-sheet-overlay ruvo-bottom-sheet-clear'],['insert',1,2,null],\
		['create',3,'view'],['prop',3,'class','ruvo-bottom-sheet'],['insert',2,3,null],\
		['create',4,'view'],['prop',4,'class','ruvo-bottom-sheet-body'],['insert',3,4,null],\
		['create',5,'view'],['prop',5,'class','ruvo-bottom-sheet-content'],['insert',4,5,null],\
		['create',6,'view'],['prop',6,'class','item'],['insert',5,6,null]";
	let css = ".item{height:60px;background:red}\
		.ruvo-bottom-sheet{background:blue;box-shadow:none;border-radius:0;animation:none}\
		.ruvo-bottom-sheet-overlay{animation:none}";
	let boxes = App::with_ops(ops, css).boxes();

	// 中身の下には 16px の余白が付く。
	assert_eq!(
		boxes,
		[[0.0, 224.0, 400.0, 76.0], [16.0, 224.0, 368.0, 60.0]]
	);
	let limited = css.replace("border-radius:0", "border-radius:0;max-height:50px");
	let boxes = App::with_ops(ops, &limited).boxes();

	assert_eq!(boxes[0], [0.0, 250.0, 400.0, 50.0]);
}

/// SwipeActions のボタンは、出ている幅を同じ幅ずつ分ける。
#[test]
fn swipe_buttons_share_the_open_width() {
	let ops = "['create',1,'view'],['prop',1,'class','ruvo-swipe'],['root',1],\
		['create',2,'view'],['prop',2,'class','ruvo-swipe-side ruvo-swipe-trailing'],\
		['prop',2,'style','width: 160px'],['insert',1,2,null],\
		['create',3,'button'],['prop',3,'class','ruvo-swipe-action'],['insert',2,3,null],\
		['create',4,'button'],['prop',4,'class','ruvo-swipe-action'],['insert',2,4,null]";
	let boxes = App::with_ops(ops, "").boxes();

	assert_eq!(
		boxes,
		[[240.0, 0.0, 80.0, 300.0], [320.0, 0.0, 80.0, 300.0]]
	);
}

/// OS を使わない BottomSheet は背景だけを暗くし、面の文字を薄くせず下端から動かす。
#[test]
fn bottom_sheet_slides_without_fading_its_contents() {
	let ops = "['create',1,'view'],['root',1],\
        ['create',2,'view'],['prop',2,'class','ruvo-overlay ruvo-bottom-sheet-overlay'],['insert',1,2,null],\
        ['create',3,'view'],['prop',3,'class','ruvo-bottom-sheet'],['insert',2,3,null],\
        ['create',4,'text'],['text',5,'閉じる'],['insert',4,5,null],['insert',3,4,null]";
	let mut app = App::with_ops(
		ops,
		".ruvo-bottom-sheet{height:100px;box-shadow:none;border-radius:0}",
	);
	app.engine.frame();
	app.advance(70.0);
	let frame = app.engine.frame();
	assert!(
		!frame
			.commands
			.iter()
			.any(|c| matches!(c, Command::PushOpacity(value) if *value < 1.0))
	);
	// 面の位置はレイアウトを変えず、描画時の変換で上げる。
	assert!(frame.commands.iter().any(|item| matches!(item,
        Command::PushTransform(Transform([_, _, _, _, 0.0, dy])) if *dy > 0.0 && *dy < 100.0)));
	app.advance(200.0);
	assert_eq!(app.boxes().last().unwrap()[1], 200.0);
	assert!(
		!app.engine.frame().commands.iter().any(|item| matches!(item,
        Command::PushTransform(Transform([_, _, _, _, _, dy])) if *dy != 0.0))
	);
}
