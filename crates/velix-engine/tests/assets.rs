//! `import` した画像とフォントの受け取りを確認する。

mod common;

use common::App;
use velix_platform::{Command, Event, Size};

/// `src/logo.png` を表示する画面。
const IMAGE: &str = "['create',1,'view'],['create',2,'image'],
	['prop',2,'src','velix-asset:src/logo.png'],['insert',1,2,null],['root',1]";

/// 描いた画像の番号と大きさを返す。
fn drawn(app: &mut App) -> Vec<(u64, f32, f32)> {
	let commands = &app.engine.frame().commands;
	let images = commands.iter().filter_map(|command| match command {
		Command::Image { id, rect, .. } => Some((*id, rect.width, rect.height)),
		_ => None,
	});

	images.collect()
}

/// 画像の読み込みが終わったことを知らせる。
fn loaded(app: &mut App, id: u64, width: f32, height: f32) {
	let result = Ok(Size { width, height });

	app.engine.handle(Event::ImageLoaded { id, result });
}

/// バイト列がホストに渡り、大きさが分かると描かれることを確認する。
#[test]
fn imported_images_are_shown() {
	let mut app = App::new();

	app.update_asset("src/logo.png", b"one");
	assert_eq!(app.record.borrow().images, []);
	let code = format!("globalThis.__velix.commit([{IMAGE}]);");
	let css = "view{align-items:flex-start}";

	app.update(vec![common::module("src/App.tsx", &code)], css);
	assert_eq!(app.record.borrow().images, [(1, b"one".to_vec())]);
	loaded(&mut app, 1, 30.0, 20.0);
	assert_eq!(drawn(&mut app), [(1, 30.0, 20.0)]);
}

/// 画像を保存し直すと、JSを動かさずに読み直し、前の画像を解放することを確認する。
#[test]
fn changed_images_are_reloaded() {
	let mut app = App::with_ops(IMAGE, "view{align-items:flex-start}");
	let logs = app.record.borrow().logs.clone();

	assert!(
		logs.iter().any(|log| log.contains("src/logo.png")),
		"{logs:?}"
	);
	app.update_asset("src/logo.png", b"one");
	let first = app.record.borrow().images[0].0;

	loaded(&mut app, first, 30.0, 20.0);
	app.update_asset("src/logo.png", b"two");
	let (second, data) = app.record.borrow().images[1].clone();

	assert_eq!(data, b"two");
	assert!(app.record.borrow().released_images.contains(&first));
	loaded(&mut app, second, 40.0, 20.0);
	assert_eq!(drawn(&mut app), [(second, 40.0, 20.0)]);
	// 同じ内容なら読み直さない。
	app.update_asset("src/logo.png", b"two");
	assert_eq!(app.record.borrow().images.len(), 2);
}

/// 期限切れのプレビューを読み直しても一時 URL やホストからの失敗理由を出さない。
#[test]
fn private_previews_are_not_logged() {
	for source in ["blob:https://example.test/temporary", "velix-photo:35"] {
		let ops = IMAGE.replace("velix-asset:src/logo.png", source);
		let mut app = App::with_ops(&ops, "");

		app.engine.handle(Event::ImageLoaded {
			id: 1,
			result: Err(format!("failed to load {source}")),
		});
		assert_eq!(app.record.borrow().logs, ["一時画像を読み込めません"]);
	}
}

/// 読めない画像とフォントが、ファイル名の分かる記録になることを確認する。
#[test]
fn unusable_assets_are_reported() {
	let mut app = App::with_ops(IMAGE, "");

	app.record.borrow_mut().logs.clear();
	app.update_asset("src/logo.png", b"unsupported");
	app.update_asset("src/broken.TTF", b"font");
	let logs = app.record.borrow().logs.clone();

	assert_eq!(logs.len(), 2, "{logs:?}");
	assert!(logs[0].contains("src/logo.png") && logs[1].contains("src/broken.TTF"));
}

/// `svg` の大きさの属性が、親の幅に広がらずに使われ、CSS があれば CSS を優先することを確認する。
#[test]
fn svg_size_attributes_set_the_box() {
	let ops = "['create',1,'view'],['create',2,'svg'],['create',3,'path'],
		['prop',3,'d','M0 0H24V24H0Z'],['prop',2,'viewBox','0 0 24 24'],
		['prop',2,'width',48],['prop',2,'height','40'],
		['insert',2,3,null],['insert',1,2,null],['root',1]";

	for (css, width, height) in [("", 48.0, 40.0), ("svg{width:20px}", 20.0, 40.0)] {
		let mut app = App::with_ops(ops, css);
		let id = app.record.borrow().images[0].0;

		loaded(&mut app, id, 48.0, 40.0);
		assert_eq!(drawn(&mut app), [(id, width, height)], "{css}");
	}
}

/// 読み込みの成功と失敗が、次のフレームで画像の要素に一度だけ届くことを確認する。
#[test]
fn image_results_reach_the_app() {
	let mut app = App::new();
	let code = "const v = globalThis.__velix;
		v.commit([['create',1,'view'],['create',2,'image'],['prop',2,'src','a.png'],
			['insert',1,2,null],['create',3,'text'],['text',4,''],['insert',3,4,null],
			['insert',1,3,null],['root',1]]);
		let seen = '';
		v.onEvent((id, type, e) => {
			if (type === 'load' || type === 'error') {
				seen += `${id}:${type}:${e.width ?? ''};`;
				v.commit([['setText',4,seen]]);
			}
		});";

	app.update(vec![common::module("src/App.tsx", code)], "");

	let size = velix_platform::Size {
		width: 4.0,
		height: 2.0,
	};

	app.engine.handle(Event::ImageLoaded {
		id: 1,
		result: Ok(size),
	});
	app.engine.handle(Event::ImageLoaded {
		id: 1,
		result: Ok(size),
	});
	app.engine.frame();
	assert!(
		app.texts().iter().any(|text| text == "2:load:4;"),
		"{:?}",
		app.texts()
	);
}

/// 画像の元の比率は、余白を除いた中身の大きさに使うことを確認する。
#[test]
fn padded_images_keep_their_ratio() {
	for height in ["height:100px", "max-height:100px"] {
		let css =
			format!("view{{flex-direction:row}} image{{padding:10px;flex-shrink:0;{height}}}");
		let code = format!("globalThis.__velix.commit([{IMAGE}]);");
		let mut app = App::new();

		app.update_asset("src/logo.png", b"one");
		app.update(vec![common::module("src/App.tsx", &code)], &css);
		loaded(&mut app, 1, 160.0, 80.0);
		assert_eq!(drawn(&mut app), [(1, 160.0, 80.0)], "{height}");
	}
}

/// 絵が同じでも、`svg` の `title` だけの変更が読み上げの名前に反映されることを確認する。
#[test]
fn svg_title_changes_update_the_label() {
	let mut app = App::new();
	let code = "const v = globalThis.__velix;
		v.commit([['create',1,'view'],['create',2,'svg'],['create',3,'title'],['text',4,'前'],
			['prop',2,'viewBox','0 0 24 24'],
			['insert',3,4,null],['insert',2,3,null],['insert',1,2,null],['root',1]]);
		v.onEvent((id, type) => {
			if (type === 'keydown') v.commit([['setText',4,'後']]);
		});";

	app.update(vec![common::module("src/App.tsx", code)], "");
	app.engine.frame();
	let label = |app: &mut App| {
		let nodes = app.engine.semantics();

		nodes.into_iter().find(|node| node.id == 2).unwrap().label
	};

	assert_eq!(label(&mut app), "前");
	app.key("x");
	app.engine.frame();
	assert_eq!(label(&mut app), "後");
}
