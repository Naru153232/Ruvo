//! フォントの再送、差し替えと切断中の削除を、描画まで通して確かめる。

mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use common::{TestPlatform, TestText, module};
use ruvo_engine::Engine;
use ruvo_js_quickjs::QuickJsEngine;
use ruvo_platform::{Command, Paragraph, TextLayout, TextSystem, Viewport};
use ruvo_protocol::{Asset, Update};

#[derive(Default)]
struct Calls {
	added: Vec<u32>,
	released: Vec<u32>,
	layouts: usize,
}

struct Text(Rc<RefCell<Calls>>);

impl TextSystem for Text {
	/// 文字の配置回数を数える。
	fn layout(&mut self, paragraph: &Paragraph, width: Option<f32>) -> Rc<dyn TextLayout> {
		self.0.borrow_mut().layouts += 1;
		TestText.layout(paragraph, width)
	}

	/// ブラウザの読み込み完了通知を模擬する。
	fn register_font(&mut self, bytes: Vec<u8>) -> Result<Vec<String>, String> {
		assert!(bytes.is_empty());
		Ok(Vec::new())
	}

	/// 空のファイルは登録せず、ほかの素材は登録番号を記録する。
	fn register_font_asset(
		&mut self,
		key: u32,
		bytes: Arc<Vec<u8>>,
	) -> Result<Vec<String>, String> {
		if bytes.is_empty() {
			return Err("空のファイル".into());
		}

		self.0.borrow_mut().added.push(key);
		Ok(vec!["Sample".into()])
	}

	/// 最後の利用元が消えたファイルを記録する。
	fn release_font_assets(&mut self, keys: &[u32]) {
		self.0.borrow_mut().released.extend_from_slice(keys);
	}
}

/// テスト用のフォントを更新として渡す。
fn update(assets: &[(&str, &[u8])], full_assets: bool) -> Update {
	Update {
		entry: "app.ts".into(),
		full_assets,
		assets: assets
			.iter()
			.map(|(id, bytes)| Asset {
				id: id.to_string(),
				data: bytes.to_vec(),
			})
			.collect(),
		..Update::default()
	}
}

/// 同じフォントの再送や失敗では再計測せず、最後の利用元を消したら解放する。
#[test]
fn font_updates_follow_the_last_successful_file() {
	let calls = Rc::new(RefCell::new(Calls::default()));
	let mut engine = Engine::new(
		TestPlatform(Default::default(), None),
		QuickJsEngine::new().unwrap(),
		Text(calls.clone()),
		Viewport::new(400.0, 300.0, 1.0),
	)
	.unwrap();
	let mut first = update(&[("a.ttf", b"first"), ("alias.otf", b"first")], true);

	first.modules.push(module(
		"app.ts",
		"globalThis.__ruvo.commit([
		['create',1,'text'],['text',2,'文字'],['insert',1,2,null],['root',1]
	]);",
	));
	engine.apply_update(first);
	assert!(
		engine
			.frame()
			.commands
			.iter()
			.any(|command| matches!(command, Command::Text(_)))
	);
	let initial = calls.borrow().layouts;

	assert!(initial > 0);

	for _ in 0..100 {
		engine.apply_update(update(
			&[("a.ttf", b"first"), ("alias.otf", b"first")],
			true,
		));
		engine.frame();
	}

	let mut broken = update(&[("a.ttf", b"")], false);

	broken.removed.push("a.ttf".into());
	engine.apply_update(broken);
	engine.apply_update(update(&[("a.ttf", b"first")], true));
	engine.frame();
	assert_eq!(calls.borrow().added.len(), 1);
	assert!(calls.borrow().released.is_empty());
	assert_eq!(calls.borrow().layouts, initial);

	engine.apply_update(update(&[("a.ttf", b"second")], false));
	engine.frame();
	assert_eq!(calls.borrow().added.len(), 2);
	assert_eq!(calls.borrow().released, calls.borrow().added[..1]);
	assert!(calls.borrow().layouts > initial);
	let previous = calls.borrow().layouts;

	engine.register_font(Vec::new()).unwrap();
	engine.frame();
	assert!(calls.borrow().layouts > previous);
	engine.apply_update(update(&[], true));
	engine.frame();
	assert_eq!(calls.borrow().released, calls.borrow().added);

	engine.apply_update(update(&[("b.ttc", b"third")], false));
	let mut deletion = update(&[], false);

	deletion.removed.push("b.ttc".into());
	engine.apply_update(deletion);
	assert_eq!(calls.borrow().added.len(), 3);
	assert_eq!(calls.borrow().released, calls.borrow().added);
}

/// 失敗した更新では元のフォントを保ち、成功時に保留中の最後の版と削除を反映する。
#[test]
fn font_registration_and_removal_wait_for_successful_code() {
	for full in [true, false] {
		let calls = Rc::new(RefCell::new(Calls::default()));
		let mut engine = Engine::new(
			TestPlatform(Default::default(), None),
			QuickJsEngine::new().unwrap(),
			Text(calls.clone()),
			Viewport::new(400.0, 300.0, 1.0),
		)
		.unwrap();
		let mut first = update(&[("old.ttf", b"old")], true);

		first.modules.push(module("app.ts", "const old = true;"));
		engine.apply_update(first);
		let mut failed = update(
			&[("temporary.ttf", b"temporary"), ("new.ttf", b"new")],
			full,
		);

		if !full {
			failed.removed.push("old.ttf".into());
		}

		failed.modules.push(module("app.ts", "throw 0;"));
		engine.apply_update(failed);
		assert_eq!(calls.borrow().added.len(), 1);
		assert!(calls.borrow().released.is_empty());
		let mut retry = update(&[], false);

		retry.removed.push("temporary.ttf".into());
		retry.modules.push(module("app.ts", "const fixed = true;"));
		engine.apply_update(retry);
		assert_eq!(calls.borrow().added.len(), 2);
		assert_eq!(calls.borrow().released, calls.borrow().added[..1]);
	}
}
