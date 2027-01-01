//! 重なり順、グラデーションの向き、角丸、アニメーションの値が CSS のとおりになることを確認する。
//! 期待する値は、同じ指定を Chromium で表示した結果と合わせてある。

mod common;

use common::App;
use ruvo_platform::{Brush, Command, PointerKind, PointerPhase, Size};

/// 根の直下に並ぶ要素。それぞれのスタイルと、中に入れる要素のスタイル。
type Item<'a> = (&'a str, &'a [&'a str]);

/// 要素を並べた画面を作る。番号は 2 から、書いた順に付ける。
fn screen(items: &[Item<'_>], css: &str) -> App {
	let mut ops = "['create',1,'view'],['root',1]".to_owned();
	let mut id = 1;
	let mut add = |parent: u32, style: &str| {
		id += 1;
		ops += &format!(
			",['create',{id},'view'],['prop',{id},'id','n{id}'],\
			['prop',{id},'style','{style}'],['insert',{parent},{id},null]"
		);
		id
	};

	for (style, children) in items {
		let parent = add(1, style);

		for child in *children {
			add(parent, child);
		}
	}

	App::with_ops(&ops, css)
}

/// 塗った四角形の幅を、描く順に返す。幅を要素の名前の代わりに使う。
fn widths(items: &[Item<'_>]) -> Vec<f32> {
	let boxes = screen(items, "view{height:40px;flex:none;background:red}").boxes();

	// 最初の1つは、画面いっぱいの根。
	boxes
		.into_iter()
		.map(|[_, _, width, _]| width)
		.filter(|width| *width < 100.0)
		.collect()
}

/// 半透明と変形の要素を、後に書いた普通の兄弟より手前に描く。
#[test]
fn faded_and_transformed_elements_are_raised() {
	for raised in [
		"opacity:.9",
		"transform:translate(0,0)",
		"position:relative",
	] {
		let first = format!("width:10px;{raised}");

		assert_eq!(
			widths(&[(&first, &[]), ("width:20px", &[])]),
			[20.0, 10.0],
			"{raised}"
		);
	}
}

/// 範囲を作らない親の中の `z-index` を、親の兄弟と比べる。範囲を作る親の外へは出さない。
#[test]
fn z_index_is_compared_in_the_nearest_context() {
	let child = ["position:absolute;width:10px;z-index:5"];
	let rival = ("position:absolute;width:20px;z-index:1", &[][..]);

	assert_eq!(
		widths(&[("position:relative;width:30px", &child), rival]),
		[30.0, 20.0, 10.0]
	);
	assert_eq!(
		widths(&[("position:relative;z-index:0;width:30px", &child), rival]),
		[30.0, 10.0, 20.0]
	);
	assert_eq!(
		widths(&[("opacity:.9;width:30px", &child), rival]),
		[30.0, 10.0, 20.0]
	);
}

/// 負の `z-index` の子は、範囲を作る最も近い祖先の背景のすぐ手前に描く。
#[test]
fn negative_layers_go_behind_plain_parents() {
	let child = ["position:absolute;width:10px;z-index:-1"];

	assert_eq!(widths(&[("width:30px", &child)]), [10.0, 30.0]);
	assert_eq!(widths(&[("width:30px;z-index:0", &child)]), [30.0, 10.0]);
}

/// `order` で並べ替えた後の順に描く。
#[test]
fn reordered_items_are_painted_in_their_new_order() {
	assert_eq!(
		widths(&[("width:10px;order:2", &[]), ("width:20px", &[])]),
		[20.0, 10.0]
	);
}

/// 親を飛び越えて描く要素も、間にある切り抜きの中に描く。
#[test]
fn raised_layers_keep_the_clips_between() {
	let mut app = screen(
		&[(
			"position:relative;overflow:hidden;width:30px;height:30px",
			&["position:relative;width:60px;height:60px;z-index:3;background:red"],
		)],
		"",
	);
	let mut depth = 0;

	for command in &app.engine.frame().commands {
		match command {
			Command::PushClip(_) => depth += 1,
			Command::PopClip => depth -= 1,
			Command::Fill { shape, .. } if shape.rect.width == 60.0 => {
				// 根と親の2つ。
				assert_eq!(depth, 2);
			}
			_ => {}
		}
	}

	assert_eq!(depth, 0);
}

/// 点の下の要素を、描く順と同じ重なり順で選ぶ。
#[test]
fn the_front_element_receives_the_pointer() {
	let mut app = screen(
		&[
			(
				"position:relative;width:80px;height:80px",
				&["position:absolute;width:50px;height:50px;z-index:5"],
			),
			(
				"position:absolute;top:0;left:0;width:80px;height:80px;z-index:1",
				&[],
			),
		],
		"#n3:hover{background:red}#n4:hover{background:blue}",
	);

	for (at, width) in [(20.0, 50.0), (70.0, 80.0)] {
		app.pointer(PointerKind::Mouse, PointerPhase::Move, at, at);

		let boxes = app.boxes();

		assert_eq!(boxes.len(), 1, "{at}: {boxes:?}");
		assert_eq!(boxes[0][2], width, "{at}");
	}
}

/// 変形のある祖先の中の `position: fixed` は、画面でなくその祖先を基準にする。
#[test]
fn transformed_ancestors_hold_fixed_elements() {
	let place = |holder: &str| {
		let parent = format!("margin:30px;width:60px;height:60px;{holder}");
		let child = "position:fixed;top:5px;left:5px;width:10px;height:10px;background:red";

		screen(&[(&parent, &[child])], "").boxes()
	};

	assert_eq!(place(""), [[5.0, 5.0, 10.0, 10.0]]);
	assert_eq!(place("transform:scale(1)"), [[35.0, 35.0, 10.0, 10.0]]);
	assert_eq!(place("filter:blur(1px)"), [[35.0, 35.0, 10.0, 10.0]]);
}

/// 変形が付いたり外れたりしたら、中の `position: fixed` を置き直す。
#[test]
fn fixed_elements_move_when_a_transform_appears() {
	let mut app = screen(
		&[(
			"margin:30px;width:60px;height:60px",
			&["position:fixed;top:5px;left:5px;width:10px;height:10px;background:red"],
		)],
		"#n2:hover{transform:scale(1)}",
	);

	assert_eq!(app.boxes()[0][0], 5.0);
	app.pointer(PointerKind::Mouse, PointerPhase::Move, 60.0, 60.0);
	assert_eq!(app.boxes()[0][0], 35.0);
	app.pointer(PointerKind::Mouse, PointerPhase::Move, 200.0, 200.0);
	assert_eq!(app.boxes()[0][0], 5.0);
}

/// 親が画面の外にあっても、その範囲の中に描く固定の要素を省かない。
#[test]
fn fixed_elements_show_even_if_their_context_is_outside() {
	let holder = "margin-top:-50px;width:30px;height:20px;z-index:1";
	let child = "position:fixed;top:5px;left:5px;width:10px;height:10px;background:red";

	assert_eq!(
		screen(&[(holder, &[child])], "").boxes(),
		[[5.0, 5.0, 10.0, 10.0]]
	);
}

/// SDK の重ねる部品は、どこに置いてもすべての要素の手前に描く。
#[test]
fn sdk_overlays_stay_on_top() {
	let mut app = App::with_ops(
		"['create',1,'view'],['root',1],
		['create',2,'view'],['prop',2,'style','z-index:0'],['insert',1,2,null],
		['create',3,'view'],['prop',3,'class','ruvo-overlay'],['insert',2,3,null],
		['create',4,'view'],['insert',1,4,null],
		['prop',4,'style','position:absolute;z-index:9;width:10px;height:10px;background:red']",
		"",
	);
	let widths: Vec<f32> = app.boxes().iter().map(|rect| rect[2]).collect();

	assert_eq!(widths, [10.0, 400.0]);
}

/// 最初のグラデーションの始点と終点を返す。
fn line(style: &str) -> [f32; 4] {
	let mut app = screen(&[(style, &[])], "");
	let commands = &app.engine.frame().commands;
	let found = commands.iter().find_map(|command| match command {
		Command::Fill {
			brush: Brush::Linear { from, to, .. },
			..
		} => Some([from.x, from.y, to.x, to.y]),
		_ => None,
	});

	found.expect("グラデーションを描く").map(f32::round)
}

/// 角へ向かうグラデーションの向きを縦横比から決め、枠線の内側から始める。
#[test]
fn gradients_follow_the_box() {
	assert_eq!(
		line("width:120px;height:80px;background:linear-gradient(to top right,red,blue)"),
		[23.0, 95.0, 97.0, -15.0]
	);
	assert_eq!(
		line(
			"width:120px;height:80px;border:10px solid red;background:linear-gradient(90deg,red,blue)"
		),
		[10.0, 40.0, 110.0, 40.0]
	);
}

/// 透けた枠線の下では、グラデーションを繰り返す。
#[test]
fn gradients_repeat_below_translucent_borders() {
	let style = "width:120px;height:80px;border:10px solid rgba(0,0,0,.2);\
		background:linear-gradient(90deg,red,blue)";
	let boxes = screen(&[(style, &[])], "").boxes();

	// 色の変わらない縦の向きは、1枚にまとめる。
	assert_eq!(
		boxes,
		[
			[-90.0, 0.0, 100.0, 80.0],
			[10.0, 0.0, 100.0, 80.0],
			[110.0, 0.0, 100.0, 80.0]
		]
	);
}

/// 割合の角丸は縦横別に決め、枠線の内側では辺ごとの太さだけ縮める。
#[test]
fn percent_radii_make_ellipses() {
	let mut app = screen(
		&[(
			"width:120px;height:80px;border-radius:50%;border-left:20px solid red;overflow:hidden",
			&[],
		)],
		"",
	);
	let commands = &app.engine.frame().commands;
	let ring = commands.iter().find_map(|command| match command {
		Command::Ring { outer, inner, .. } => Some((outer.radii[0], inner.radii[0])),
		_ => None,
	});
	let size = |width, height| Size { width, height };

	assert_eq!(ring, Some((size(60.0, 40.0), size(40.0, 40.0))));
}

/// 途中で止めたアニメーションの、最初の塗りの左端を返す。
fn paused(style: &str, frames: &str) -> f32 {
	let style = format!(
		"position:absolute;width:10px;height:10px;background:red;{style};\
		animation:k 1s linear -.5s paused"
	);

	screen(&[(&style, &[])], &format!("@keyframes k{{{frames}}}")).boxes()[0][0]
}

/// `!important` はアニメーションに勝ち、キーフレームの中では効かない。
#[test]
fn important_declarations_beat_animations() {
	let frames = "from{left:0}to{left:100px}";

	assert_eq!(paused("left:10px", frames), 50.0);
	assert_eq!(paused("left:10px !important", frames), 10.0);
	assert_eq!(
		paused("left:10px", "from{left:0 !important}to{left:90px}"),
		50.0
	);
}

/// 途中で止めたアニメーションの、最初の変形を返す。
fn halfway(style: &str, from: &str, to: &str) -> [f32; 6] {
	let style = format!("width:100px;height:100px;{style};animation:k 1s linear -.5s paused");
	let css = format!("@keyframes k{{from{{{from}}}to{{{to}}}}}");
	let mut app = screen(&[(&style, &[])], &css);
	let commands = &app.engine.frame().commands;
	let found = commands.iter().find_map(|command| match command {
		Command::PushTransform(transform) => Some(transform.0),
		_ => None,
	});

	found
		.expect("変形して描く")
		.map(|value| (value * 100.0).round() / 100.0)
}

/// 種類の違う変形の間を行列で求め、`transform-origin` も少しずつ変える。
#[test]
fn unlike_transforms_are_mixed_as_matrices() {
	// 中央を基準に、20px の半分だけ動き、90度の半分だけ回る。
	assert_eq!(
		halfway("", "transform:translateX(20px)", "transform:rotate(90deg)"),
		[0.71, 0.71, -0.71, 0.71, 60.0, -20.71]
	);
	// 基準は 0 と 100px の中間。
	assert_eq!(
		halfway(
			"transform:scale(.5)",
			"transform-origin:0 0",
			"transform-origin:100% 100%"
		),
		[0.5, 0.0, 0.0, 0.5, 25.0, 25.0]
	);
}

/// 影がない状態からの変化では、位置と広がりも 0 から始める。
#[test]
fn shadows_grow_from_nothing() {
	let style = "width:50px;height:50px;animation:k 1s linear -.5s paused";
	let css = "@keyframes k{from{box-shadow:none}to{box-shadow:20px 20px 0 10px red}}";
	let mut app = screen(&[(style, &[])], css);
	let commands = &app.engine.frame().commands;
	let shadow = commands.iter().find_map(|command| match command {
		Command::Shadow { shape, color, .. } => Some((shape.rect, color.a)),
		_ => None,
	});
	let (rect, alpha) = shadow.expect("影を描く");

	assert_eq!((rect.x, rect.y, rect.width, alpha), (5.0, 5.0, 60.0, 0.5));
}

/// 配置を変えない z-index、部品の境界、削除と番号の再利用を連続して切り替える。
#[test]
fn layer_order_tracks_style_and_tree_mutations() {
	let code = r#"
		const v = globalThis.__ruvo;
		v.commit([
			["create",1,"view"],["root",1],
			["create",2,"view"],["insert",1,2,null],
			["create",3,"view"],["prop",3,"class","front"],["insert",2,3,null],
			["create",4,"view"],["prop",4,"class","rival"],["insert",1,4,null]
		]);
		const changes = [
			[["prop", 3, "style", "z-index:0"]],
			[["prop", 3, "style", null]],
			[["prop", 2, "data-glass-container", "chips"]],
			[["prop", 2, "data-glass-container", null]],
			[["remove", 3]],
			[["create",3,"view"],["prop",3,"class","front"],["insert",2,3,null]]
		];
		v.onEvent((id, type) => {
			if (type === "keydown" && changes.length) v.commit(changes.shift());
		});
	"#;
	let mut app = App::new();

	app.update(
		vec![common::module("src/App.tsx", code)],
		".front, .rival { position:absolute; height:30px; background:blue }
		.front { width:10px; z-index:2 } .rival { width:20px; z-index:1 }",
	);

	for expected in [
		&[20, 10][..],
		&[10, 20],
		&[20, 10],
		&[10, 20],
		&[20, 10],
		&[20],
		&[20, 10],
	] {
		let widths: Vec<_> = app.boxes().iter().map(|item| item[2] as i32).collect();

		assert_eq!(widths, expected);
		assert!(app.errors().is_empty(), "{:?}", app.errors());
		app.key("k");
	}
}
