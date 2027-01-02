//! SDK のガラスを、OS の表示や動く画面の有無を切り替えてメモリ内で描く。

mod common;

use common::App;
use ruvo_compiler::Compiler;
use ruvo_platform::{Command, Event, OverlayContent, PointerKind, PointerPhase, WheelEvent};

/// TSX をコンパイルし、横400、高さ300の画面に描く。
fn glass(body: &str, native: bool, separates: bool) -> App {
	let folder = tempfile::tempdir().unwrap();
	let source = format!(
		r#"
		import {{ ComboBox, GlassContainer, GlassView, ScrollView, Text, View }} from "ruvo";
		export default function App() {{
			return ({body});
		}}
		"#
	);

	std::fs::write(folder.path().join("App.tsx"), source).unwrap();

	let update = Compiler::new(folder.path(), "App.tsx").build_all().unwrap();
	let mut app = App::new();

	app.record.borrow_mut().glass = native;
	app.record.borrow_mut().separates = separates;
	app.engine.apply_update(update.into_update(1));
	app.engine.frame();
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	app
}

/// ガラスの装飾を後から入れても、空の中身や先頭のぼかしを切り離さない。
#[test]
fn translated_glass_keeps_the_backdrop_with_its_background() {
	for inside in ["", "<Text>次へ</Text>"] {
		let body = format!(
			r#"<GlassContainer spacing={{24}}>
				<GlassView style="width:380px;height:200px;transform:translateX(5px)">
					{inside}
				</GlassView>
			</GlassContainer>"#
		);
		let plain = glass(&body, false, false);
		let split = glass(&body, false, true);
		let commands = &split.engine.last_frame().commands;

		assert!(split.engine.front().is_none());
		assert_eq!(commands, &plain.engine.last_frame().commands);
		assert!(
			commands
				.iter()
				.any(|c| matches!(c, Command::Backdrop { .. }))
		);
	}
}

/// 候補を開いたときだけ2枚目のガラスが現れる。OS でも Ruvo でも行を押して閉じられる。
#[test]
fn combo_box_opens_and_picks_on_both_glass_surfaces() {
	let body = r#"<ComboBox value="" options={["Tokyo", "Toronto", "Osaka"]}
		onChange={v => console.log(v)} />"#;

	for native in [false, true] {
		let mut app = glass(body, native, false);
		// OS のガラスではタッチ、Ruvo のぼかしではマウスで押す。
		let press = |app: &mut App, x, y| {
			if native {
				app.pointer(PointerKind::Touch, PointerPhase::Down, x, y);
				app.pointer(PointerKind::Touch, PointerPhase::Up, x, y);
				app.engine.frame();
			} else {
				app.click(x, y);
			}
		};
		let layers = |app: &App| {
			if native {
				app.record.borrow().overlays.len()
			} else {
				backdrops(app).1
			}
		};

		assert_eq!(layers(&app), 1);
		press(&mut app, 20.0, 20.0);
		app.advance(16.0);
		assert_eq!(layers(&app), 2, "{:?}", app.errors());
		press(&mut app, 30.0, 77.0);
		app.advance(16.0);
		assert_eq!(layers(&app), 1, "{:?}", app.errors());
		assert_eq!(app.record.borrow().logs, ["Tokyo"]);
	}
}

/// 絞り込み前の長い一覧でも、上矢印で末尾に移ったときは実際にその行を描く。
#[test]
fn combo_box_scrolls_to_the_last_keyboard_option() {
	let body =
		r#"<ComboBox value="" options={Array.from({ length: 5000 }, (_, i) => "City" + i)} />"#;
	let mut app = glass(body, false, false);

	app.click(20.0, 20.0);
	app.advance(16.0);
	assert!(
		app.texts().iter().any(|text| text == "City0"),
		"{:?}",
		app.errors()
	);
	app.key("ArrowUp");
	app.advance(16.0);
	app.advance(16.0);
	let shown = app.texts();

	assert!(
		shown.iter().any(|text| text == "City4999"),
		"{shown:?} {:?}",
		app.errors()
	);
}

/// 親を動かしたときだけガラスの面が動き、候補をスクロールしても後ろには伝えない。
#[test]
fn combo_box_panel_tracks_the_field_and_contains_scroll() {
	let body = r#"<ScrollView>
			<View style="height:80px;flex-shrink:0" />
			<ComboBox aria-label="City" value=""
				options={Array.from({ length: 50 }, (_, i) => "City" + i)}
				onChange={v => console.log(v)} />
			<View style="height:1000px;flex-shrink:0" />
		</ScrollView>"#;
	let mut app = glass(body, false, false);

	app.click(20.0, 100.0);
	app.advance(16.0);
	let position = |app: &mut App| {
		app.boxes()
			.into_iter()
			.find(|rect| rect[2] == 384.0)
			.expect("候補の面")[1]
	};
	let before = position(&mut app);

	for (y, delta_y, expected) in [
		(15.0, 40.0, "City0"),
		(160.0, 88.0, "City2"),
		(160.0, 3000.0, "City49"),
		(160.0, 50.0, "City49"),
	] {
		app.engine.handle(Event::Wheel(WheelEvent {
			x: 40.0,
			y,
			delta_x: 0.0,
			delta_y,
		}));
		app.advance(16.0);
		app.advance(16.0);
		assert_eq!(position(&mut app), before - 40.0);
		assert!(app.texts().iter().any(|text| text == expected));
	}

	app.advance(200.0);
	let nodes = app.engine.semantics();
	let row = nodes.iter().find(|item| item.label == "City49").unwrap();

	assert!(row.pressable);
	assert!(app.engine.accessibility_activate(row.id));
	app.advance(16.0);
	assert_eq!(app.record.borrow().logs, ["City49"]);
}

/// ガラスが画面外に出たら、移動中の画面を手前の面へ一度だけ移す。
#[test]
fn offscreen_native_glass_does_not_claim_the_moving_screen() {
	let app = glass(
		r#"<View>
			<View style="width:400px;height:300px;transform:translateX(340px);background:blue">
				<GlassView style="width:60px;height:60px;margin-left:120px;backdrop-filter:none" />
			</View>
		</View>"#,
		true,
		true,
	);
	let front = app.engine.front().expect("動いている画面");
	let filled = |command: &Command| matches!(command, Command::Fill { .. });

	assert_eq!(front.offset.x, 340.0);
	assert!(front.scene.commands.iter().any(filled));
	assert!(!app.engine.last_frame().commands.iter().any(filled));
	assert!(app.record.borrow().overlays.is_empty());
	assert!(app.engine.glass_layer().is_none());
}

/// 見えている OS のガラスを含む画面は通常描画にとどめ、中の文字だけをガラスの手前に置く。
#[test]
fn visible_native_glass_keeps_the_moving_screen_in_place() {
	let app = glass(
		r#"<View>
			<View style="width:400px;height:300px;transform:translateX(5px);background:blue">
				<GlassView style="width:60px;height:60px"><Text>次へ</Text></GlassView>
			</View>
		</View>"#,
		true,
		true,
	);
	let top = app.engine.glass_layer().expect("ガラスの手前の面");
	let label = |command: &Command| matches!(command, Command::Text(run) if run.text == "次へ");

	assert!(app.engine.front().is_none());
	assert!(top.commands.iter().any(label));
	assert!(!app.engine.last_frame().commands.iter().any(label));
	assert!(matches!(
		app.record.borrow().overlays[0].content,
		OverlayContent::Glass { .. }
	));
}

/// 先の OS のガラスに重なって通常描画に戻るときも、既に振り分けた命令はそのまま使う。
#[test]
fn overlapping_glass_cannot_move_an_already_routed_screen() {
	let body = r#"<View>
		<GlassView style="position:absolute;width:90px;height:90px" />
		<View style="width:400px;height:300px;transform:translateX(5px);background:blue">
			<GlassView style="width:60px;height:60px;backdrop-filter:none">
				<Text>次へ</Text>
			</GlassView>
		</View>
	</View>"#;
	let plain = glass(body, true, false);
	let split = glass(body, true, true);
	let top = split.engine.glass_layer().expect("先のガラスの手前");

	assert!(split.engine.front().is_none());
	assert_eq!(split.record.borrow().overlays.len(), 1);
	assert_eq!(top.commands, plain.engine.glass_layer().unwrap().commands);
	assert!(
		top.commands
			.iter()
			.any(|command| matches!(command, Command::Text(run) if run.text == "次へ"))
	);
}

/// ガイドと同じ間隔でガラスを並べる。
const PAIR: &str = r#"
	<GlassContainer spacing={24} style={{ flexDirection: "row", gap: 8, padding: 16 }}>
		<GlassView padding={16} interactive><Text>戻る</Text></GlassView>
		<GlassView padding={16} interactive><Text>進む</Text></GlassView>
	</GlassContainer>"#;

/// 結合したぼかしと、独立したぼかしをそれぞれ数える。
fn backdrops(app: &App) -> (usize, usize) {
	let (mut merged, mut separate) = (0, 0);

	for command in &app.engine.last_frame().commands {
		match command {
			Command::Backdrop {
				outline: Some(_), ..
			} => merged += 1,
			Command::Backdrop { outline: None, .. } => separate += 1,
			_ => {}
		}
	}

	(merged, separate)
}

/// 根でも通常の View の下でも、同じ範囲の近いガラスは1つの形になる。
#[test]
fn wrapped_glass_keeps_the_same_outline() {
	for body in [PAIR.to_owned(), format!("<View>{PAIR}</View>")] {
		assert_eq!(backdrops(&glass(&body, false, false)), (1, 0));

		let apart = body.replace("gap: 8", "gap: 32");

		assert_eq!(backdrops(&glass(&apart, false, false)), (0, 2));
	}
}

/// 違うまとまりは区別し、どちらのガラスにもそのまとまりの番号と距離を渡す。
#[test]
fn native_glass_keeps_the_nearest_container() {
	let app = glass(&format!("<View>{PAIR}{PAIR}</View>"), true, false);
	let groups: Vec<_> = app
		.record
		.borrow()
		.overlays
		.iter()
		.filter_map(|item| match item.content {
			OverlayContent::Glass { container, .. } => container,
			_ => None,
		})
		.collect();

	assert_eq!(groups.len(), 4);
	assert_eq!(groups[0], groups[1]);
	assert_eq!(groups[2], groups[3]);
	assert_ne!(groups[0].0, groups[2].0);
	assert!(groups.iter().all(|group| group.1 == 24.0));
	assert_eq!(backdrops(&app), (0, 0));
}

/// ガラスを使わないときは、ホストの対応の有無によらず前の命令配列を引き継ぐ。
#[test]
fn frames_without_native_glass_reuse_commands() {
	let mut app = App::new();

	app.update(
		vec![common::module(
			"src/App.tsx",
			r#"
			const ops = [["create", 1, "view"], ["root", 1]];
			for (let i = 0; i < 1000; i++) {
				const id = i * 2 + 2;
				ops.push(["create", id, "text"], ["text", id + 1, "行 " + i],
					["insert", id, id + 1, null], ["insert", 1, id, null]);
			}
			globalThis.__ruvo.commit(ops);
			"#,
		)],
		"text{position:absolute;left:0;top:0;width:300px;height:20px}",
	);

	for native in [false, true] {
		app.record.borrow_mut().glass = native;

		let before = app.engine.last_frame().commands.as_ptr();
		// 前の画面との比較用に 2 枚を交互に使う。2 回後に同じ領域へ戻る。
		app.engine.snapshot_frame();
		let commands = &app.engine.snapshot_frame().commands;
		let texts = commands.iter().filter(|c| matches!(c, Command::Text(_)));

		assert_eq!(texts.count(), 1000);
		assert_eq!(before, commands.as_ptr());
		assert!(app.engine.glass_layer().is_none());
	}
}

/// OS で押したときに子も変形するよう、ガラスごとに中身を分け、文字を二重に描かない。
#[test]
fn interactive_glass_owns_its_label_and_keeps_the_hit_target() {
	let mut app = glass(
		r#"<View style="padding:20px">
			<GlassView interactive role="button" onPress={() => console.log("選択")}
				style="width:160px;height:48px;border-radius:24px">
				<Text>時間割を選択</Text>
			</GlassView>
			<GlassView interactive style="height:48px"><Text>別の枠</Text></GlassView>
		</View>"#,
		true,
		false,
	);

	app.engine.enable_glass_children();
	app.engine.snapshot_frame();

	let children = app.engine.glass_children();
	let label = |cmd: &Command| matches!(cmd, Command::Text(run) if run.text == "時間割を選択");

	assert_eq!(children.len(), 2);
	assert_eq!(children[0].0, app.record.borrow().overlays[0].node);
	assert_eq!(children[0].1.size.width, 160.0);
	assert_eq!(children[0].1.size.height, 48.0);
	assert_eq!(
		children[0].1.commands.first(),
		Some(&Command::PushTransform(
			ruvo_platform::Transform::translate(-20.0, -20.0)
		))
	);
	assert_eq!(children[0].1.commands.last(), Some(&Command::PopTransform));
	assert!(children[0].1.commands.iter().any(label));
	assert!(!children[1].1.commands.iter().any(label));
	assert!(!app.engine.last_frame().commands.iter().any(label));
	assert!(app.engine.glass_layer().is_none());

	for phase in [PointerPhase::Down, PointerPhase::Up] {
		app.pointer(PointerKind::Touch, phase, 40.0, 40.0);
		app.engine.frame();
	}

	assert_eq!(app.record.borrow().logs, ["選択"]);
}

/// ガラスの子だけを動かせない場合、上面を残す。兄弟のガラスに命令を混ぜない。
#[test]
fn glass_with_ancestor_effect_stays_on_top() {
	let mut app = glass(
		r#"<View>
			<GlassView interactive><Text>中身</Text></GlassView>
			<View style="opacity:0.5"><GlassView interactive><Text>半透明</Text></GlassView></View>
		</View>"#,
		true,
		false,
	);

	app.engine.enable_glass_children();
	app.engine.snapshot_frame();
	assert_eq!(app.engine.glass_children().len(), 1);

	let top = app.engine.glass_layer().expect("半透明の上面");
	let texts: Vec<_> = top
		.commands
		.iter()
		.filter_map(|cmd| match cmd {
			Command::Text(run) => Some(run.text.as_str()),
			_ => None,
		})
		.collect();

	assert_eq!(texts, ["半透明"]);
}

/// 吹き出しの透明な背景では、面に重ならないタブバーを表示したまま操作だけを止める。
#[test]
fn popover_blocks_native_views_but_only_hides_intersections() {
	let ops = "['create',1,'view'],['create',2,'native'],['prop',2,'view','tabBar'],
		['prop',2,'data','{}'],['insert',1,2,null],
		['create',3,'native'],['prop',3,'view','app_ad'],['prop',3,'data','{}'],['insert',1,3,null],
		['create',4,'view'],['prop',4,'class','popup'],['prop',4,'data-popover-overlay','true'],
		['create',5,'view'],['prop',5,'class','panel'],['prop',5,'data-glass','regular'],
		['insert',4,5,null],['insert',1,4,null],['root',1]";
	let css = "native { height:50px; width:200px }
		.popup { position:fixed; inset:0; z-index:10 }
		.panel { position:absolute; left:0; top:60px; width:100px; height:30px }";
	let mut app = App::with_ops(ops, css);

	app.record.borrow_mut().glass = true;
	app.engine.snapshot_frame();

	let record = app.record.borrow();
	let find = |id| {
		record
			.overlays
			.iter()
			.find(|overlay| overlay.node == id)
			.unwrap()
	};

	assert!(find(2).visible && find(2).blocked);
	assert!(!find(3).visible && find(3).blocked);
	assert!(find(5).visible && !find(5).blocked);
}
