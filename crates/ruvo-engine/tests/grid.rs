//! Gridの列と行の大きさ、置く場所、揃え方を、画面に出た位置で確認する。
//! 位置は画面の画素に揃うので、端数のある期待値は四捨五入してある。

mod common;

use common::App;

/// 幅400、高さ300の根をGridにして子を並べ、色の付いた子の位置を返す。
fn place(root: &str, children: &[&str]) -> Vec<[f32; 4]> {
	let items: Vec<(&str, &str)> = children.iter().map(|style| (*style, "")).collect();

	place_with_content(root, &items)
}

/// `place` と同じだが、子の中に2つ目のスタイルの箱を1つ入れる。空なら入れない。
fn place_with_content(root: &str, children: &[(&str, &str)]) -> Vec<[f32; 4]> {
	let mut ops = String::from("['create',1,'view'],['prop',1,'class','root'],['root',1]");
	let mut css = format!(".root{{display:grid;{root}}} .item{{background:red}}");

	for (index, (style, content)) in children.iter().enumerate() {
		let id = index * 2 + 2;

		ops += &format!(
			",['create',{id},'view'],['prop',{id},'class','item c{id}'],['insert',1,{id},null]"
		);
		css += &format!(".c{id}{{{style}}}");

		if !content.is_empty() {
			let inner = id + 1;

			ops += &format!(
				",['create',{inner},'view'],['prop',{inner},'class','c{inner}'],
				['insert',{id},{inner},null]"
			);
			css += &format!(".c{inner}{{{content}}}");
		}
	}

	let mut app = App::with_ops(&ops, &css);

	assert_eq!(app.record.borrow().logs, Vec::<String>::new());
	app.boxes()
}

/// 子の左端と幅だけを取り出す。
fn columns(boxes: &[[f32; 4]]) -> Vec<(f32, f32)> {
	boxes.iter().map(|rect| (rect[0], rect[2])).collect()
}

/// 子の上端と高さだけを取り出す。
fn rows(boxes: &[[f32; 4]]) -> Vec<(f32, f32)> {
	boxes.iter().map(|rect| (rect[1], rect[3])).collect()
}

/// 固定の長さ、割合、`fr` の列が、間隔を除いた幅を分けることを確認する。
#[test]
fn fixed_percent_and_flexible_columns() {
	let root = "grid-template-columns:50px 25% 1fr 2fr;column-gap:10px;grid-template-rows:20px";

	assert_eq!(
		columns(&place(root, &["", "", "", ""])),
		[(0.0, 50.0), (60.0, 100.0), (170.0, 73.0), (253.0, 147.0)]
	);
}

/// `repeat()` で列を増やし、子が書いた順に次の行へ進むことを確認する。
#[test]
fn items_flow_into_the_next_row() {
	let root = "grid-template-columns:repeat(2,1fr);grid-auto-rows:30px;gap:10px 20px";

	assert_eq!(
		place(root, &["", "", ""]),
		[
			[0.0, 0.0, 190.0, 30.0],
			[210.0, 0.0, 190.0, 30.0],
			[0.0, 40.0, 190.0, 30.0],
		]
	);
}

/// 大きさの指定がない列は1列になり、行は画面の残りを等分することを確認する。
#[test]
fn auto_tracks_stretch() {
	assert_eq!(
		rows(&place("", &["", "height:50px"])),
		[(0.0, 125.0), (125.0, 50.0)]
	);
	let start = "align-content:start;justify-content:start";
	let boxes = place_with_content(
		start,
		&[("", "width:70px;height:20px"), ("height:50px", "")],
	);

	assert_eq!(boxes, [[0.0, 0.0, 70.0, 20.0], [0.0, 20.0, 70.0, 50.0]]);
}

/// 線の番号、負の番号、`span` で置く場所を決められることを確認する。
#[test]
fn lines_and_spans_choose_the_area() {
	let root = "grid-template-columns:repeat(4,100px);grid-auto-rows:20px";
	let boxes = place(
		root,
		&[
			"grid-column:2 / 4",
			"grid-column:1 / -1",
			"grid-column:span 2;grid-row:3 / span 2",
			"grid-column-end:-1;grid-row-start:1",
			"grid-area:5 / 3 / 7 / 2",
		],
	);

	assert_eq!(boxes[0], [100.0, 0.0, 200.0, 20.0]);
	assert_eq!(boxes[1], [0.0, 20.0, 400.0, 20.0]);
	assert_eq!(boxes[2], [0.0, 40.0, 200.0, 40.0]);
	assert_eq!(boxes[3], [300.0, 0.0, 100.0, 20.0]);
	assert_eq!(boxes[4], [100.0, 80.0, 100.0, 40.0]);
}

/// 明示した範囲より前の線を使うと、前に列が増えることを確認する。
#[test]
fn implicit_tracks_grow_before_the_grid() {
	let root = "grid-template-columns:100px;grid-auto-columns:30px;grid-auto-rows:20px;
		justify-content:start";
	let boxes = place(root, &["grid-column:-3", "grid-column:1", "grid-column:3"]);

	assert_eq!(columns(&boxes), [(0.0, 30.0), (30.0, 100.0), (160.0, 30.0)]);
}

/// 空きに戻らない並べ方と、`dense` で空きを埋める並べ方の違いを確認する。
#[test]
fn dense_flow_fills_earlier_gaps() {
	let items = ["grid-column:span 2", "grid-column:span 2", ""];
	let root = "grid-template-columns:repeat(3,100px);grid-auto-rows:20px";

	assert_eq!(place(root, &items)[2], [200.0, 20.0, 100.0, 20.0]);
	let dense = format!("{root};grid-auto-flow:dense");

	assert_eq!(place(&dense, &items)[2], [200.0, 0.0, 100.0, 20.0]);
}

/// `grid-auto-flow: column` で縦に並べてから次の列に進むことを確認する。
#[test]
fn column_flow_fills_rows_first() {
	let root = "grid-auto-flow:column;grid-template-rows:20px 30px;grid-auto-columns:50px 70px;
		justify-content:start";

	assert_eq!(
		place(root, &["", "", ""]),
		[
			[0.0, 0.0, 50.0, 20.0],
			[0.0, 20.0, 50.0, 30.0],
			[50.0, 0.0, 70.0, 20.0],
		]
	);
}

/// 行だけを指定した子が重なるときは、列を増やして横に並べることを確認する。
#[test]
fn items_locked_to_a_row_never_overlap() {
	let root = "grid-template-columns:50px 50px;grid-auto-columns:30px;grid-auto-rows:20px;
		justify-content:start";
	let boxes = place(root, &["grid-area:1 / 2", "grid-row:1;grid-column:span 2"]);

	assert_eq!(columns(&boxes), [(50.0, 50.0), (100.0, 60.0)]);
}

/// `order` の順に置くことを確認する。
#[test]
fn order_changes_the_placement() {
	let root = "grid-template-columns:100px 100px;grid-auto-rows:20px";
	let boxes = place(root, &["order:1", "width:10px"]);

	assert!(boxes.contains(&[100.0, 0.0, 100.0, 20.0]), "{boxes:?}");
	assert!(boxes.contains(&[0.0, 0.0, 10.0, 20.0]), "{boxes:?}");
}

/// `minmax()`、`min-content`、`max-content`、`fit-content()` が中身に従うことを確認する。
#[test]
fn intrinsic_tracks_follow_their_content() {
	let ops = "['create',1,'view'],['prop',1,'class','root'],['root',1],
		['create',2,'view'],['prop',2,'class','a'],['text',3,'aaaa bbbbbb'],['insert',2,3,null],
		['insert',1,2,null],['create',4,'view'],['prop',4,'class','a'],['insert',1,4,null]";
	let widths = |track: &str| {
		let css =
			format!(".root{{display:grid;grid-template-columns:{track} 1fr}} .a{{background:red}}");

		App::with_ops(ops, &css).boxes()[0][2]
	};

	assert_eq!(widths("min-content"), 60.0);
	assert_eq!(widths("max-content"), 110.0);
	assert_eq!(widths("auto"), 110.0);
	assert_eq!(widths("fit-content(80px)"), 80.0);
	assert_eq!(widths("fit-content(30px)"), 60.0);
	assert_eq!(widths("minmax(20px,90px)"), 90.0);
	assert_eq!(widths("minmax(150px,90px)"), 150.0);
}

/// `fr` の列は中身より小さくならず、`minmax(0, 1fr)` なら等分することを確認する。
#[test]
fn flexible_tracks_keep_their_content() {
	let items = [("", "width:300px;height:10px"), ("", "")];
	let auto = place_with_content("grid-template-columns:1fr 1fr", &items);

	assert_eq!(columns(&auto), [(0.0, 300.0), (300.0, 100.0)]);
	let zero = place_with_content("grid-template-columns:repeat(2,minmax(0,1fr))", &items);

	assert_eq!(columns(&zero), [(0.0, 200.0), (200.0, 200.0)]);
	let hidden = [("overflow:hidden", "width:300px;height:10px"), ("", "")];
	let hidden = place_with_content("grid-template-columns:1fr 1fr", &hidden);

	assert_eq!(columns(&hidden), [(0.0, 200.0), (200.0, 200.0)]);
}

/// `fr` の合計が1に満たないときは、その割合だけを使うことを確認する。
#[test]
fn small_flex_factors_leave_space() {
	let boxes = place("grid-template-columns:0.25fr 0.25fr", &["", ""]);

	assert_eq!(columns(&boxes), [(0.0, 100.0), (100.0, 100.0)]);
}

/// 複数の列にまたがる子が足りない分だけ列を広げることを確認する。
#[test]
fn spanning_items_grow_their_tracks() {
	let root = "grid-template-columns:auto auto 50px;column-gap:10px;justify-content:start";
	let boxes = place_with_content(
		root,
		&[
			("grid-column:span 2", "width:130px;height:10px"),
			("grid-row:2", "width:20px;height:10px"),
			("grid-row:2", ""),
		],
	);

	assert_eq!(columns(&boxes), [(0.0, 130.0), (0.0, 70.0), (80.0, 50.0)]);
}

/// `auto-fill` は空の列を残し、`auto-fit` は空の列を消すことを確認する。
#[test]
fn automatic_repetition_fills_the_width() {
	let items = ["", ""];
	let fill = "grid-template-columns:repeat(auto-fill,minmax(90px,1fr));column-gap:10px";

	// 両端を丸めて 92.5px の列を並べる。列間は 10px のまま、4 列で 400px に収まる。
	assert_eq!(columns(&place(fill, &items)), [(0.0, 93.0), (103.0, 92.0)]);
	assert_eq!(
		columns(&place(fill, &[""; 4])),
		[(0.0, 93.0), (103.0, 92.0), (205.0, 93.0), (308.0, 92.0)]
	);
	let fit = "grid-template-columns:repeat(auto-fit,minmax(90px,1fr));column-gap:10px";

	assert_eq!(columns(&place(fit, &items)), [(0.0, 195.0), (205.0, 195.0)]);
	let mixed = "grid-template-columns:100px repeat(auto-fill,40px 60px)";

	assert_eq!(
		columns(&place(mixed, &["", "", "", "", "", "", "", ""]))[6..],
		[(340.0, 60.0), (0.0, 100.0)]
	);
}

/// 列と行の全体を揃える指定を確認する。
#[test]
fn tracks_are_distributed() {
	let x = |justify: &str| {
		let root = format!("grid-template-columns:100px 100px;justify-content:{justify}");
		let boxes = place(&root, &["", ""]);

		(boxes[0][0], boxes[1][0])
	};

	assert_eq!(x("start"), (0.0, 100.0));
	assert_eq!(x("end"), (200.0, 300.0));
	assert_eq!(x("center"), (100.0, 200.0));
	assert_eq!(x("space-between"), (0.0, 300.0));
	assert_eq!(x("space-around"), (50.0, 250.0));
	let boxes = place(
		"grid-template-rows:50px 50px;place-content:space-evenly stretch",
		&["", ""],
	);

	assert_eq!(rows(&boxes), [(67.0, 50.0), (183.0, 50.0)]);
}

/// 場所の中での子の揃え方と、`auto` の余白を確認する。
#[test]
fn items_align_inside_their_area() {
	let root = "grid-template-columns:200px 200px;grid-auto-rows:100px;place-items:center end";
	let size = "width:50px;height:20px";
	let boxes = place(
		root,
		&[
			size,
			&format!("{size};place-self:end start"),
			&format!("{size};margin:auto"),
			&format!("{size};justify-self:center;align-self:stretch;margin:5px"),
		],
	);

	assert_eq!(boxes[0], [150.0, 40.0, 50.0, 20.0]);
	assert_eq!(boxes[1], [200.0, 80.0, 50.0, 20.0]);
	assert_eq!(boxes[2], [75.0, 140.0, 50.0, 20.0]);
	assert_eq!(boxes[3], [275.0, 105.0, 50.0, 20.0]);
}

/// 割合の大きさ、余白、最小と最大が、置かれた場所を基準にすることを確認する。
#[test]
fn percentages_use_the_area() {
	let root = "grid-template-columns:200px 200px;grid-auto-rows:100px";
	let boxes = place(
		root,
		&[
			"width:50%;height:50%",
			"max-width:25%;min-height:120%",
			"margin:10%",
		],
	);

	assert_eq!(boxes[0], [0.0, 0.0, 100.0, 50.0]);
	assert_eq!(boxes[1], [200.0, 0.0, 50.0, 120.0]);
	assert_eq!(boxes[2], [20.0, 120.0, 160.0, 60.0]);
}

/// 縦横比を持つ子が、列の幅から高さを決めることを確認する。
#[test]
fn aspect_ratio_sets_the_row_height() {
	let root = "grid-template-columns:1fr 1fr;align-content:start";
	let boxes = place(root, &["aspect-ratio:2", "", "aspect-ratio:1;height:50px"]);

	assert_eq!(boxes[0], [0.0, 0.0, 200.0, 100.0]);
	assert_eq!(boxes[1], [200.0, 0.0, 200.0, 100.0]);
	assert_eq!(boxes[2], [0.0, 100.0, 50.0, 50.0]);
}

/// 縦横比で決まる幅が、中身より狭くならないことを確認する。
#[test]
fn aspect_ratio_never_clips_the_content() {
	let root = "grid-template-columns:auto 1fr;align-content:start";
	let items = [
		("aspect-ratio:1;height:20px", "width:60px;height:10px"),
		("", ""),
	];

	assert_eq!(
		columns(&place_with_content(root, &items)),
		[(0.0, 60.0), (60.0, 340.0)]
	);
}

/// 最大が固定の列は、中身が大きくても広がらないことを確認する。
#[test]
fn fixed_maximums_limit_automatic_minimums() {
	let root = "grid-template-columns:minmax(auto,70px) 1fr;align-content:start";
	let boxes = place_with_content(root, &[("", "width:90px;height:10px"), ("height:10px", "")]);

	assert_eq!(columns(&boxes), [(0.0, 70.0), (70.0, 330.0)]);
}

/// 同じ行の子が基線で揃うことを確認する。
#[test]
fn baselines_align_in_a_row() {
	let ops = "['create',1,'view'],['prop',1,'class','root'],['root',1],
		['create',2,'text'],['prop',2,'class','a'],['text',3,'a'],['insert',2,3,null],
		['insert',1,2,null],
		['create',4,'text'],['prop',4,'class','a b'],['text',5,'b'],['insert',4,5,null],
		['insert',1,4,null]";
	let css = ".root{display:grid;grid-template-columns:50px 50px;align-items:baseline;
		align-content:start} .a{background:red} .b{padding-top:30px}";

	assert_eq!(
		App::with_ops(ops, css).boxes(),
		[[0.0, 30.0, 50.0, 20.0], [50.0, 0.0, 50.0, 50.0]]
	);
}

/// 中身に合わせるGridの幅と高さが、列と行の合計になることを確認する。
#[test]
fn the_grid_fits_its_content() {
	let ops = "['create',1,'view'],['prop',1,'class','root'],['root',1],
		['create',2,'view'],['prop',2,'class','grid'],['insert',1,2,null],
		['create',3,'view'],['prop',3,'class','a'],['insert',2,3,null],
		['create',4,'view'],['prop',4,'class','b'],['insert',2,4,null]";
	let boxes = |grid: &str| {
		let css = format!(
			".root{{align-items:flex-start}} .grid{{display:grid;background:red;{grid}}}
			.a{{width:30px;height:10px}} .b{{width:60px;height:20px}}"
		);

		App::with_ops(ops, &css).boxes()[0]
	};
	let auto = "grid-template-columns:auto auto;gap:5px;padding:10px";

	assert_eq!(boxes(auto), [0.0, 0.0, 115.0, 40.0]);
	let equal = "grid-template-columns:1fr 1fr;gap:5px";

	assert_eq!(boxes(equal), [0.0, 0.0, 125.0, 20.0]);
	let equal_rows = "grid-auto-rows:1fr;row-gap:5px";

	assert_eq!(boxes(equal_rows), [0.0, 0.0, 60.0, 45.0]);
	let limited = "grid-auto-rows:minmax(10px,100px);max-height:80px";

	assert_eq!(boxes(limited), [0.0, 0.0, 60.0, 80.0]);
}

/// 高さが中身で決まるときの割合の行が、決まった後の高さを基準にすることを確認する。
#[test]
fn percent_rows_use_the_resolved_height() {
	let ops = "['create',1,'view'],['root',1],['create',2,'view'],['prop',2,'class','grid'],
		['insert',1,2,null],['create',3,'view'],['prop',3,'class','a'],['insert',2,3,null],
		['create',4,'view'],['prop',4,'class','a'],['insert',2,4,null]";
	let css = ".grid{display:grid;grid-template-rows:75% 25%} .a{background:red;min-height:40px}";
	let boxes = App::with_ops(ops, css).boxes();

	assert_eq!(rows(&boxes), [(0.0, 60.0), (60.0, 40.0)]);
}

/// 絶対配置の子は場所を取らず、位置の指定がなければGridの揃え方に従うことを確認する。
#[test]
fn absolute_children_do_not_take_a_cell() {
	let root = "position:relative;grid-template-columns:100px 100px;grid-auto-rows:20px;
		place-items:center end";
	let boxes = place(
		root,
		&["position:absolute;width:40px;height:20px", "width:10px"],
	);

	assert!(boxes.contains(&[360.0, 140.0, 40.0, 20.0]), "{boxes:?}");
	assert!(boxes.contains(&[90.0, 10.0, 10.0, 0.0]), "{boxes:?}");
}

/// 文字列も1つの子として列に入り、列の幅で折り返すことを確認する。
#[test]
fn text_wraps_in_its_column() {
	let ops = "['create',1,'view'],['prop',1,'class','root'],['root',1],
		['text',2,'aaaa bbbb'],['insert',1,2,null],
		['create',3,'view'],['prop',3,'class','a'],['insert',1,3,null]";
	let css = ".root{display:grid;grid-template-columns:50px 50px;align-content:start}
		.a{background:red}";
	let mut app = App::with_ops(ops, css);

	assert_eq!(app.boxes(), [[50.0, 0.0, 50.0, 40.0]]);
	assert_eq!(app.texts(), ["aaaa", "bbbb"]);
}

/// 大きすぎる番号や繰り返しでも、止まったり壊れたりしないことを確認する。
#[test]
fn huge_grids_are_limited() {
	let boxes = place(
		"grid-template-columns:repeat(1000000,1px);grid-auto-rows:1px",
		&[
			"grid-column:2000000000",
			"grid-row:span 2000000000",
			"grid-row:-2000000000",
		],
	);

	// 画面の外に出た子は描かない。
	assert!(!boxes.is_empty());
	assert!(boxes.iter().flatten().all(|value| value.is_finite()));
}

/// 読めない値を、行番号の付いた警告にすることを確認する。
#[test]
fn invalid_values_are_reported() {
	for declaration in [
		"grid-template-columns: 1fr -5px",
		"grid-template-columns: minmax(1fr, 10px)",
		"grid-template-columns: repeat(0, 1fr)",
		"grid-template-columns: repeat(auto-fill, 1fr)",
		"grid-template-columns: repeat(auto-fill, 10px) repeat(auto-fit, 10px)",
		"grid-template-columns: repeat(auto-fill, 10px) auto",
		"grid-auto-rows: repeat(2, 1fr)",
		"grid-column: 0",
		"grid-column: span 0",
		"grid-row: 1 / 2 / 3",
		"grid-auto-flow: row column",
	] {
		let sheet = ruvo_engine::css::sheet::parse_sheet(&format!(".a {{\n{declaration};\n}}"));
		let warnings: Vec<_> = sheet
			.warnings
			.iter()
			.map(|w| (w.line, &*w.message))
			.collect();
		let expected = format!("Unsupported value: {declaration}");

		assert_eq!(warnings, [(2, &*expected)]);
	}
}

/// 絶対配置の子は、`grid-column` と `grid-row` で決まる場所を基準にすることを確認する。
#[test]
fn absolute_children_use_the_grid_area() {
	let root = "position:relative;padding:10px;grid-template-columns:[a] 100px [b] 50px 60px;\
		grid-template-rows:20px 30px;gap:5px;align-content:start;justify-content:start";
	let at = |style: &str, extra: &str| {
		let child = format!("position:absolute;inset:0;{style}");

		place(&format!("{root};{extra}"), &[&child])[0]
	};

	assert_eq!(
		at("grid-column:2/3;grid-row:2/3", ""),
		[115.0, 35.0, 50.0, 30.0]
	);
	assert_eq!(
		at("grid-column:a / b;grid-row:1 / -1", ""),
		[10.0, 10.0, 100.0, 55.0]
	);
	// `auto` の側は、余白の外側の端まで広がる。
	assert_eq!(at("grid-column:2 / auto", ""), [115.0, 0.0, 285.0, 300.0]);
	assert_eq!(
		at("grid-column:1/2;grid-row:1/2", "direction:rtl"),
		[290.0, 10.0, 100.0, 20.0]
	);
}
