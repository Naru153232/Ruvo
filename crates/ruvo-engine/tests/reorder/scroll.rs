//! 並べ替え中の自動スクロールと、その後の高さ変更による補正を検査する。

use super::{fixture, grip};
use ruvo_platform::{Event, PointerKind, PointerPhase, WheelEvent};

/// 末尾に着いた後は、行を外へ引いても枠や余白の分だけ行き過ぎたり戻ったりしない。
#[test]
fn auto_scroll_ends_at_the_measured_content_box() {
	let source = r#"
		import { ReorderableList, View, moveItem, state } from "ruvo";
		import "./App.css";
		const rows = state(Array.from({ length: 10 }, (_, i) => String(i)));

		/** CSS で高さを制限し、枠と上下の異なる余白を持たせる。 */
		export default function App() {
			return <View><ReorderableList
				height={300}
				data={rows.value}
				keyExtractor={item => item}
				itemLabel={item => "grip-" + item}
				renderItem={() => <View style={{ height: 28 }} />}
				onScroll={event => console.log("at-" + event.top)}
				onLayout={event => console.log("height-" + event.height)}
				onMove={(from, to) => {
					console.log("move-" + from + "-" + to);
					rows.value = moveItem(rows.value, from, to);
				}}
			/></View>;
		}
	"#;
	let css = ".ruvo-reorder {
		max-height: 200px; padding: 7px 0 13px; border: 2px solid black; box-sizing: border-box;
	}";
	let mut app = fixture(ruvo_js_quickjs::QuickJsEngine::new().unwrap(), source, css);
	let held = grip(&app, "0");
	let x = held.x + 20.0;

	assert!(
		app.record
			.borrow()
			.logs
			.iter()
			.any(|line| line == "height-200")
	);

	app.pointer(PointerKind::Mouse, PointerPhase::Down, x, held.y + 18.0);
	app.advance(16.0);
	app.pointer(PointerKind::Mouse, PointerPhase::Move, x, 197.0);

	for _ in 0..35 {
		app.advance(16.0);
	}

	// 45px が 10 行、内側は 176px。通常のスクロールで進めるのも 274px まで。
	let record = app.record.clone();
	let last = || record.borrow().logs.last().cloned().unwrap_or_default();

	assert_eq!(last(), "at-274");
	app.pointer(PointerKind::Mouse, PointerPhase::Up, x, 197.0);
	app.advance(0.0);
	app.advance(200.0);
	assert_eq!(last(), "move-0-9");
	assert!((grip(&app, "0").y - 140.0).abs() < 0.1);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}

/// 並べ替え後に親が描き直さなくても、上の行の最初の高さ変更から表示位置を保つ。
#[test]
fn first_resize_after_drop_keeps_the_scroll_anchor() {
	let source = r#"
		import { ReorderableList, View, moveItem, state } from "ruvo";
		import "./App.css";
		const rows = state(["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"]);
		const expanded = state(false);

		/** 手動で進める描画時刻だけを使い、実行中の実時間に影響されないようにする。 */
		function expandLater(start: number) {
			/** 確定後 400 ミリ秒のフレームで読み込みを完了する。 */
			function check(now: number) {
				if (now - start < 400) {
					requestAnimationFrame(check);
				} else {
					expanded.value = true;
				}
			}

			requestAnimationFrame(check);
		}

		/** 一覧の外へスクロールした行の中身だけを再配置する。 */
		function First() {
			return <View style={{ height: expanded.value ? 68 : 28 }}
				onLayout={event => console.log("first-" + event.height)} />;
		}

		/** 親の並べ替えが済んだ後、先頭行の読み込みが終わる。 */
		export default function App() {
			return <ReorderableList
				height={230}
				data={rows.value}
				keyExtractor={item => item}
				itemLabel={item => "grip-" + item}
				renderItem={item => item === "A" ? <First /> : <View style={{ height: 28 }} />}
				onMove={(from, to) => {
					rows.value = moveItem(rows.value, from, to);
					requestAnimationFrame(expandLater);
				}}
			/>;
		}
	"#;
	let mut app = fixture(ruvo_js_quickjs::QuickJsEngine::new().unwrap(), source, "");

	assert!(app.engine.handle(Event::Wheel(WheelEvent {
		x: 50.0,
		y: 50.0,
		delta_x: 0.0,
		delta_y: 90.0,
	})));
	app.advance(16.0);

	let from = grip(&app, "D");
	let goal = grip(&app, "E").y;
	let x = from.x + 20.0;
	let record = app.record.clone();
	// 先頭行の実測値で、行自体が伸びたことを確認する。
	let expanded = || record.borrow().logs.iter().any(|entry| entry == "first-68");

	app.pointer(PointerKind::Mouse, PointerPhase::Down, x, from.y + 20.0);
	app.pointer(PointerKind::Mouse, PointerPhase::Move, x, goal + 15.0);
	app.advance(16.0);
	app.pointer(PointerKind::Mouse, PointerPhase::Up, x, goal + 15.0);
	app.advance(0.0);
	app.advance(200.0);
	assert_eq!(grip(&app, "D").y, goal);
	assert!(!expanded());

	// 高さが変わる描画と、その次の描画の両方で表示位置を保つ。
	app.advance(200.0);
	assert!(expanded());
	assert_eq!(grip(&app, "D").y, goal);
	app.advance(16.0);
	assert_eq!(grip(&app, "D").y, goal);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}

/// つまみを引く間は、端で一覧だけが動き続けても指と読み上げの位置を一致させる。
#[test]
fn auto_scroll_updates_the_held_grip_each_frame() {
	let source = r#"
		import { ReorderableList, View, moveItem, state } from "ruvo";
		const rows = state(Array.from({length: 24}, (_, index) => String(index)));

		/** 下端付近で引き続けられる長さの一覧を作る。 */
		export default function App() {
			return <ReorderableList
				height={300}
				data={rows.value}
				keyExtractor={item => item}
				itemLabel={item => "grip-" + item}
				renderItem={() => <View style={{ height: 28 }} />}
				onMove={(from, to) => rows.value = moveItem(rows.value, from, to)}
			/>;
		}
	"#;
	let mut app = fixture(ruvo_js_quickjs::QuickJsEngine::new().unwrap(), source, "");
	let held = grip(&app, "1");
	let x = held.x + 20.0;

	app.pointer(PointerKind::Mouse, PointerPhase::Down, x, held.y + 18.0);
	app.advance(16.0);
	app.engine.defer_semantics();
	app.pointer(PointerKind::Mouse, PointerPhase::Move, x, 295.0);
	let start = grip(&app, "0").y;

	for elapsed in [16.0, 8.0, 8.0, 15.2, 16.7, 16.7] {
		app.advance(elapsed);
		assert!(!app.engine.defer_semantics());
		let y = grip(&app, "1").y;

		assert!((y - 277.0).abs() < 0.1, "{y}");
	}

	assert!(grip(&app, "0").y < start - 40.0);
	app.pointer(PointerKind::Mouse, PointerPhase::Up, x, 295.0);
	app.advance(0.0);
	assert!((grip(&app, "1").y - 277.0).abs() < 0.1);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}
