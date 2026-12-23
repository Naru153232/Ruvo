//! 実際のサンプルを読み、JS の数値補間と Rust のフレーム処理を一緒に検証する。
mod common;

use common::App;
use std::path::Path;
use velix_compiler::Compiler;
use velix_js_quickjs::QuickJsEngine;
use velix_platform::{Event, JsEngine, Lifecycle, Viewport};

/// 数値の描画結果をアプリの見出しやボタンと区別して読み取る。
fn values<J: JsEngine>(app: &mut App<J>) -> Vec<i32> {
	app.texts()
		.iter()
		.filter_map(|text| text.strip_suffix(" %")?.parse().ok())
		.collect()
}

/// 画面に公開されたボタンの名前から操作する。
fn press<J: JsEngine>(app: &mut App<J>, name: &str) {
	let button = app
		.engine
		.semantics()
		.into_iter()
		.find(|node| node.label == name)
		.unwrap();

	assert!(app.engine.accessibility_activate(button.id));
}

/// 途中での行き過ぎ、背面の停止、最後のフレーム、軽減設定を確かめる。
fn check_motions<J: JsEngine>(js: J) {
	let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/motion");
	let mut compiler = Compiler::new(root, "src/App.tsx");
	let mut app = App::from_js(js);

	app.engine
		.apply_update(compiler.build_all().unwrap().into_update(1));
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	assert_eq!(values(&mut app), [0, 0]);
	press(&mut app, "再生");
	app.advance(320.0);
	let midway = values(&mut app);

	assert!((62..=66).contains(&midway[0]), "{midway:?}");
	assert!(midway[1] > 100, "{midway:?}");
	app.engine.handle(Event::Lifecycle(Lifecycle::Background));
	app.advance(10_000.0);
	assert_eq!(values(&mut app), midway);
	app.engine.handle(Event::Lifecycle(Lifecycle::Active));
	app.advance(100.0);
	assert!(values(&mut app)[0] < 100);
	app.advance(3000.0);
	assert_eq!(values(&mut app), [100, 100]);
	app.record.borrow_mut().frame_requested = false;
	app.advance(16.0);
	assert!(!app.record.borrow().frame_requested);
	press(&mut app, "リセット");
	assert_eq!(values(&mut app), [0, 0]);
	let mut viewport = Viewport::new(390.0, 844.0, 2.0);

	viewport.reduced_motion = true;
	app.engine.handle(Event::Viewport(viewport));
	press(&mut app, "再生");
	assert_eq!(values(&mut app), [100, 100]);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}

/// QuickJS のフレームごとにアプリの状態を更新する。
#[test]
fn animation_quickjs() {
	check_motions(QuickJsEngine::new().unwrap());
}

/// Apple の JS エンジンでも同じ時計と描画を確認する。
#[cfg(target_vendor = "apple")]
#[test]
fn animation_javascriptcore() {
	check_motions(velix_js_jsc::JscEngine::new().unwrap());
}

/// 背面で初めて補間を読み込んだ場合も、復帰時点から数える。
/// 保存時に機能を外したら古い状態の動作を中止し、もう一度追加できる。
fn change_motion(js: impl JsEngine) {
	let tmp = tempfile::tempdir().unwrap();
	let file = tmp.path().join("App.tsx");
	let plain = r#"
		import { Button, state } from "velix";
		const amount = state(0);
		export default function App() {
			return <Button onPress={() => amount.value++}>{Math.round(amount.value) + " %"}</Button>;
		}
	"#;
	let moving = r#"
		import { Button, state, onAppEvent } from "velix";
		const amount = state(0);
		async function play() {
			const { animate } = await import("velix/animation");
			animate(amount, 100, { duration: 1000 });
		}
		onAppEvent("pause", play);
		export default function App() {
			return <Button onPress={play}>{Math.round(amount.value) + " %"}</Button>;
		}
	"#;
	let mut compiler = Compiler::new(tmp.path(), "App.tsx");
	let mut apply = |rev, source: &str| {
		std::fs::write(&file, source).unwrap();
		compiler
			.apply_changes(std::slice::from_ref(&file))
			.unwrap()
			.into_update(rev)
	};
	let mut app = App::from_js(js);

	app.engine.apply_update(apply(1, moving));
	assert_eq!(values(&mut app), [0]);
	app.engine.handle(Event::Lifecycle(Lifecycle::Background));
	app.advance(5000.0);
	app.engine.handle(Event::Lifecycle(Lifecycle::Active));
	app.advance(300.0);
	let halfway = values(&mut app)[0];

	assert!((29..=31).contains(&halfway), "{halfway}");
	let without = apply(2, plain);

	assert!(without.removed.iter().any(|id| id == "velix/animation"));
	app.engine.apply_update(without);
	app.advance(2000.0);
	assert_eq!(values(&mut app), [halfway]);
	press(&mut app, &format!("{halfway} %"));
	app.engine.apply_update(apply(3, moving));
	let label = format!("{} %", halfway + 1);

	press(&mut app, &label);
	app.advance(1500.0);
	assert_eq!(values(&mut app), [100]);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}

/// QuickJS で追加、削除、再追加を確認する。
#[test]
fn optional_animation_quickjs() {
	change_motion(QuickJsEngine::new().unwrap());
}

/// Apple の JS エンジンでも遅延評価と解除を確認する。
#[cfg(target_vendor = "apple")]
#[test]
fn optional_animation_javascriptcore() {
	change_motion(velix_js_jsc::JscEngine::new().unwrap());
}
