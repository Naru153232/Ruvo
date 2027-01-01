//! 実際の SDK を読み、並べ替えの確定前後で各行の表示位置を追う。

mod common;
#[path = "reorder/scroll.rs"]
mod scroll;

use common::App;
use ruvo_compiler::Compiler;
use ruvo_platform::{Event, JsEngine, PointerEvent, PointerKind, PointerPhase, Rect, Viewport};

/// 中央に背の高い行を挟み、並べ替え先と指を離す位置に少し差を付ける。
fn list(js: impl JsEngine, css: &str) -> App<impl JsEngine> {
	let source = r#"
		import { ReorderableList, View, moveItem, state } from "ruvo";
		import "./App.css";
		const rows = state(["A", "B", "C", "D", "E"]);

		/** 並べ替えの通知を受けた更新で、親がその場で並びを変える。 */
		export default function App() {
			return <ReorderableList
				data={rows.value}
				keyExtractor={item => item}
				itemLabel={item => "grip-" + item}
				renderItem={item => <View style={{ height: item === "C" ? 60 : 28 }} />}
				onMove={(from, to) => rows.value = moveItem(rows.value, from, to)}
			/>;
		}
	"#;

	fixture(js, source, css)
}

/// SDK とスタイルを組み込み、最初の配置まで進める。
fn fixture(js: impl JsEngine, source: &str, css: &str) -> App<impl JsEngine> {
	let root = tempfile::tempdir().unwrap();

	std::fs::write(root.path().join("App.tsx"), source).unwrap();
	std::fs::write(root.path().join("App.css"), css).unwrap();
	let mut compiler = Compiler::new(root.path(), "App.tsx");
	let mut app = App::from_js(js);

	app.engine
		.apply_update(compiler.build_all().unwrap().into_update(1));
	app.advance(16.0);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	app
}

/// 読み上げ用のつまみから、配列の順序にかかわらず指定した行の変形後の位置を得る。
fn grip(app: &App<impl JsEngine>, name: &str) -> Rect {
	let suffix = format!("grip-{name}");

	app.engine
		.semantics()
		.iter()
		.find(|node| node.label.ends_with(&suffix))
		.unwrap()
		.bounds
}

/// 5 行すべての位置をまとめて返す。
fn grips(app: &App<impl JsEngine>) -> [Rect; 5] {
	["A", "B", "C", "D", "E"].map(|name| grip(app, name))
}

/// 並びが変わっても離した直後の絵は動かず、各行が残りの距離だけを移動する。
fn check_drop(js: impl JsEngine, down: bool, wait: f64) {
	let mut app = list(js, "");
	let before = grips(&app);
	let (from, to, sign) = if down { (1, 3, 1.0) } else { (3, 1, -1.0) };
	let height = before[1].y - before[0].y;
	let x = before[from].x + 20.0;
	let y = before[from].y + 20.0;
	let dy = before[to].y - before[from].y - sign * 10.0;
	let mut goal = before.map(|rect| rect.y);

	assert!(before[2].y - before[1].y > height);
	goal[from] = before[to].y;
	goal[2] -= sign * height;
	goal[to] -= sign * height;
	app.pointer(PointerKind::Mouse, PointerPhase::Down, x, y);
	app.advance(16.0);
	app.pointer(PointerKind::Mouse, PointerPhase::Move, x, y + dy);
	app.advance(16.0);
	app.advance(wait);
	let last = grips(&app).map(|rect| rect.y);

	assert!((last[from] - before[from].y - dy).abs() < 0.1, "{last:?}");
	app.pointer(PointerKind::Mouse, PointerPhase::Up, x, y + dy);
	app.advance(0.0);
	let released = grips(&app).map(|rect| rect.y);

	for i in 0..5 {
		assert!(
			(released[i] - last[i]).abs() <= 1.0,
			"{last:?} → {released:?}"
		);
	}

	check_frames(&mut app, from, released, goal);
}

/// 確定までの各フレームで目標を通り過ぎたり、逆へ動いたりしないことを調べる。
fn check_frames(app: &mut App<impl JsEngine>, from: usize, mut last: [f32; 5], goal: [f32; 5]) {
	let mut midway = false;

	for _ in 0..20 {
		app.advance(16.0);
		let now = grips(app).map(|rect| rect.y);

		for i in 0..5 {
			let range = last[i].min(goal[i]) - 0.1..=last[i].max(goal[i]) + 0.1;

			assert!(range.contains(&now[i]), "{last:?} → {now:?} → {goal:?}");
		}

		midway |= (now[from] - goal[from]).abs() > 0.1 && (now[from] - last[from]).abs() > 0.1;
		last = now;
	}

	assert!(midway);
	assert!(
		last.iter().zip(goal).all(|(a, b)| (a - b).abs() < 0.1),
		"{last:?} → {goal:?}"
	);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}

/// 隣の行が移動を終えた後と移動中の両方で、上下へ並べ替える。
#[test]
fn drop_keeps_row_positions() {
	for (down, wait) in [(true, 220.0), (false, 220.0), (true, 16.0), (false, 16.0)] {
		check_drop(ruvo_js_quickjs::QuickJsEngine::new().unwrap(), down, wait);
	}
}

/// 行の本文から長押ししたときも、最初の移動だけで行を入れ替えて離せる。
#[test]
fn long_press_counts_the_first_move_in_both_directions() {
	for (from, to) in [(1, 3), (3, 1)] {
		let mut app = list(ruvo_js_quickjs::QuickJsEngine::new().unwrap(), "");
		let before = grips(&app);
		let start = before[from].y + 20.0;
		let end = before[to].y + 20.0;

		app.pointer(PointerKind::Touch, PointerPhase::Down, 40.0, start);
		app.advance(800.0);
		app.pointer(PointerKind::Touch, PointerPhase::Move, 40.0, end);
		app.advance(16.0);
		assert!((grips(&app)[from].y + 20.0 - end).abs() < 0.1);
		app.pointer(PointerKind::Touch, PointerPhase::Up, 40.0, end);
		app.advance(0.0);
		assert!((grips(&app)[from].y + 20.0 - end).abs() < 0.1);
		app.advance(200.0);
		assert_eq!(grips(&app)[from].y, before[to].y);
		assert!(app.errors().is_empty(), "{:?}", app.errors());
	}
}

/// 先につかんだ指を動かさず、別の指を行の本文へ置く。
fn second_touch(y: f32) -> PointerEvent {
	PointerEvent {
		id: 2,
		kind: PointerKind::Touch,
		phase: PointerPhase::Down,
		x: 40.0,
		y,
		button: Default::default(),
		modifiers: Default::default(),
		pen: Default::default(),
	}
}

/// つまみを持った指だけで移動し、もう一方が残っていても全行が滑らかに確定する。
#[test]
fn grip_tracks_one_touch_until_drop() {
	for cancel_other in [false, true] {
		let mut app = list(ruvo_js_quickjs::QuickJsEngine::new().unwrap(), "");
		let before = grips(&app);
		let x = before[1].x + 20.0;
		let start = before[1].y + 20.0;
		let end = before[3].y + 10.0;
		let other = second_touch(before[3].y + 20.0);
		let moved = PointerEvent {
			phase: PointerPhase::Move,
			y: before[0].y + 20.0,
			..other
		};

		app.pointer(PointerKind::Touch, PointerPhase::Down, x, start);
		app.advance(16.0);
		app.engine.handle(Event::Pointer(other));
		app.engine.handle(Event::Pointer(moved));
		app.advance(16.0);
		assert_eq!(grips(&app), before);

		if cancel_other {
			app.engine.handle(Event::Pointer(PointerEvent {
				phase: PointerPhase::Cancel,
				..moved
			}));
		}

		app.pointer(PointerKind::Touch, PointerPhase::Move, x, end);
		app.advance(16.0);
		let held = grips(&app);

		assert!((held[1].y + 20.0 - end).abs() < 0.1);
		app.pointer(PointerKind::Touch, PointerPhase::Up, x, end);
		app.advance(0.0);
		assert_eq!(grips(&app), held);
		let mut goal = before.map(|rect| rect.y);
		let height = goal[1] - goal[0];

		goal[1] = before[3].y;
		goal[2] -= height;
		goal[3] -= height;
		check_frames(&mut app, 1, held.map(|rect| rect.y), goal);

		if !cancel_other {
			app.engine.handle(Event::Pointer(PointerEvent {
				phase: PointerPhase::Up,
				..moved
			}));
			app.advance(200.0);
			assert_eq!(grips(&app).map(|rect| rect.y), goal);
		}
	}
}

/// 移動通知を挟まないときも、長押しした指を離すまで別の指では確定しない。
#[test]
fn long_press_uses_the_owning_release_without_a_move() {
	for phase in [PointerPhase::Up, PointerPhase::Cancel] {
		let mut app = list(ruvo_js_quickjs::QuickJsEngine::new().unwrap(), "");
		let before = grips(&app);
		let start = before[1].y + 20.0;
		let end = before[3].y + 20.0;
		let second = second_touch(start);

		app.pointer(PointerKind::Touch, PointerPhase::Down, 40.0, start);
		app.advance(800.0);
		app.engine.handle(Event::Pointer(second));
		app.engine.handle(Event::Pointer(PointerEvent {
			phase,
			y: before[0].y + 20.0,
			..second
		}));
		app.advance(16.0);
		assert_eq!(grips(&app), before);
		app.pointer(PointerKind::Touch, PointerPhase::Up, 40.0, end);
		app.advance(0.0);
		// 移動は描かれていないので、確定フレームでは元の位置を保ってから移動先へ向かう。
		let released = grips(&app).map(|rect| rect.y);
		let mut goal = before.map(|rect| rect.y);
		let height = goal[1] - goal[0];

		assert_eq!(released, goal);
		goal[1] = before[3].y;
		goal[2] -= height;
		goal[3] -= height;
		check_frames(&mut app, 1, released, goal);
	}
}

/// 動きを減らす設定のときも、キャンセルで元に戻せて、次の移動をすぐに確定できる。
#[test]
fn reduced_motion_respects_cancel_and_skips_settling() {
	let mut app = list(ruvo_js_quickjs::QuickJsEngine::new().unwrap(), "");
	let mut viewport = Viewport::new(400.0, 300.0, 1.0);

	viewport.reduced_motion = true;
	app.engine.handle(Event::Viewport(viewport));
	app.advance(16.0);
	let before = grips(&app);
	let x = before[1].x + 20.0;
	let y = before[1].y + 20.0;
	let drop_y = before[3].y + 10.0;

	for phase in [PointerPhase::Cancel, PointerPhase::Up] {
		app.pointer(PointerKind::Touch, PointerPhase::Down, x, y);
		app.advance(16.0);
		app.pointer(PointerKind::Touch, PointerPhase::Move, x, drop_y);
		app.advance(16.0);
		assert!((grips(&app)[1].y + 20.0 - drop_y).abs() < 0.1);
		app.pointer(PointerKind::Touch, phase, x, drop_y);
		app.advance(0.0);

		if phase == PointerPhase::Cancel {
			assert_eq!(grips(&app), before);
		} else {
			assert_eq!(grips(&app)[1].y, before[3].y);
		}
	}

	app.advance(320.0);
	assert_eq!(grips(&app)[1].y, before[3].y);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}

/// 行間や補間時間を変えたときも、移動距離を実際の配置から求める。
#[test]
fn custom_separation_and_transition() {
	let mut app = list(
		ruvo_js_quickjs::QuickJsEngine::new().unwrap(),
		".ruvo-reorder { gap: 5px }\n\
		.ruvo-reorder-row:not(.ruvo-reorder-lifted) { transition: transform 400ms linear }",
	);
	let before = grips(&app);
	let x = before[1].x + 20.0;
	let y = before[1].y + 20.0;
	let goal = before[3].y;

	app.pointer(PointerKind::Mouse, PointerPhase::Down, x, y);
	app.advance(16.0);
	app.pointer(PointerKind::Mouse, PointerPhase::Move, x, goal + 8.0);
	app.advance(32.0);
	let last = grips(&app);

	assert!((last[1].y - goal + 12.0).abs() < 0.1, "{last:?}");
	app.pointer(PointerKind::Mouse, PointerPhase::Up, x, goal + 8.0);
	app.advance(0.0);
	assert_eq!(grips(&app), last);
	app.advance(200.0);
	let half = grips(&app);

	assert!((half[1].y - goal + 6.0).abs() < 0.1, "{half:?}");
	app.advance(200.0);
	assert_eq!(grips(&app)[1].y, goal);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}

/// 横移動を優先するアプリの指定が、縦の並べ替えを確定した瞬間だけ外れない。
#[test]
fn drop_preserves_horizontal_translation() {
	let mut app = list(
		ruvo_js_quickjs::QuickJsEngine::new().unwrap(),
		".ruvo-reorder-row { transform: translateX(-12px) !important }",
	);
	let before = grips(&app);
	let x = before[1].x + 20.0;
	let y = before[1].y + 20.0;
	let goal = before[3].y;

	app.pointer(PointerKind::Mouse, PointerPhase::Down, x, y);
	app.pointer(PointerKind::Mouse, PointerPhase::Move, x, goal + 10.0);
	app.advance(16.0);

	let last = grips(&app).map(|rect| rect.x);

	assert_eq!(last, before.map(|rect| rect.x));
	app.pointer(PointerKind::Mouse, PointerPhase::Up, x, goal + 10.0);

	for elapsed in [0.0, 75.0, 90.0] {
		app.advance(elapsed);
		assert_eq!(grips(&app).map(|rect| rect.x), last);
	}

	assert_eq!(grips(&app)[1].y, goal);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}

/// Apple の JS エンジンでも、同じ時計で移動を追う。
#[cfg(target_vendor = "apple")]
#[test]
fn drop_with_javascriptcore() {
	check_drop(ruvo_js_jsc::JscEngine::new().unwrap(), true, 220.0);
}
