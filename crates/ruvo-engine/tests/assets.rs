//! `import` した画像とフォントの受け取りを確認する。

mod common;

use common::App;
use ruvo_platform::{Command, Event, Size};

/// `src/logo.png` を表示する画面。
const IMAGE: &str = "['create',1,'view'],['create',2,'image'],
	['prop',2,'src','ruvo-asset:src/logo.png'],['insert',1,2,null],['root',1]";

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
	let code = format!("globalThis.__ruvo.commit([{IMAGE}]);");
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
	for source in ["blob:https://example.test/temporary", "ruvo-photo:35"] {
		let ops = IMAGE.replace("ruvo-asset:src/logo.png", source);
		let mut app = App::with_ops(&ops, "");

		app.engine.handle(Event::ImageLoaded {
			id: 1,
			result: Err(format!("failed to load {source}")),
		});
		assert_eq!(
			app.record.borrow().logs,
			["Cannot load the temporary image"]
		);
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

/// 1つの `svg` を描き、ホストに渡した最後の文書を返す。
fn svg_markup(app: &mut App) -> String {
	app.engine.frame();
	let markup = app.record.borrow().images.last().unwrap().1.clone();

	String::from_utf8(markup).unwrap()
}

/// `svg` の中に `path` を置いた画面を作る。`more` に属性の指定を加える。
fn svg_ops(more: &str) -> String {
	format!(
		"['create',1,'view'],['create',2,'svg'],['create',3,'path'],
		['prop',3,'d','M0 0H24V24H0Z'],{more}['insert',2,3,null],['insert',1,2,null],['root',1]"
	)
}

/// 枠の比が `viewBox` と違うと枠の大きさの文書を作り、同じなら作り直さないことを確認する。
#[test]
fn svg_documents_follow_the_shape_of_the_box() {
	let ops = svg_ops("['prop',2,'viewBox','0 0 320 512'],");
	let square = "svg{width:24px;height:24px}";
	let mut app = App::with_ops(&ops, square);

	assert!(svg_markup(&mut app).contains("width=\"24\" height=\"24\""));
	app.update(vec![], "svg{width:48px;height:48px}");
	svg_markup(&mut app);
	assert_eq!(app.record.borrow().images.len(), 1, "同じ比");
	app.update(vec![], "svg{width:48px;height:24px;padding:2px}");
	assert!(svg_markup(&mut app).contains("width=\"44\" height=\"20\""));
	assert_eq!(app.record.borrow().images.len(), 2);

	// 同じ比の枠では、元の大きさの文書を使い回す。
	let mut app = App::with_ops(&ops, "svg{width:32px}");

	assert!(svg_markup(&mut app).contains("width=\"320\" height=\"512\""));

	// `viewBox` がなければ、拡大も縮小もしない。
	let mut app = App::with_ops(&svg_ops("['prop',2,'width',80],"), square);

	assert!(svg_markup(&mut app).contains("width=\"24\" height=\"24\""));
}

/// 隠した `svg` は、表示したときに描くことを確認する。
#[test]
fn hidden_svgs_are_drawn_when_shown() {
	let mut app = App::with_ops(&svg_ops(""), "svg{display:none}");

	app.engine.frame();
	assert_eq!(app.record.borrow().images, []);
	app.update(vec![], "svg{display:flex}");
	assert!(svg_markup(&mut app).contains("<path"));
}

/// 新しい色の書き方と変数が、SVGの処理で読める値になることを確認する。
#[test]
fn svg_colors_and_variables_are_resolved() {
	for (value, expected) in [
		("rebeccapurple", " fill=\"#663399ff\""),
		("rgb(120 40 200 / 70%)", " fill=\"#7828c8b3\""),
		("oklch(62.8% 0.2577 29.23)", " fill=\"#ff0000ff\""),
		("currentcolor", " fill=\"currentColor\""),
		("url(#a) hwb(0 0% 0%)", " fill=\"url(#a) #ff0000ff\""),
		("var(--c)", " fill=\"#0000ffff\""),
		("var(--none)", "Z\"></path>"),
		("NONE", " fill=\"none\""),
	] {
		let css = "svg{--c:blue}";
		let ops = svg_ops(&format!("['prop',3,'fill','{value}'],"));
		let markup = svg_markup(&mut App::with_ops(&ops, css));

		assert!(markup.contains(expected), "{value}: {markup}");

		let ops = svg_ops(&format!("['prop',3,'style','fill:{value}'],"));
		let markup = svg_markup(&mut App::with_ops(&ops, css));

		assert!(markup.contains(expected), "style {value}: {markup}");
	}

	let ops = svg_ops("['prop',3,'strokeWidth','var(--w)'],");
	let markup = svg_markup(&mut App::with_ops(&ops, "svg{--w:2.5px}"));

	assert!(markup.contains("stroke-width=\"2.5px\""), "{markup}");
}

/// 中の要素の `style` に書いた不透明度と変形が属性になり、使えない値を知らせることを確認する。
#[test]
fn svg_part_styles_become_attributes() {
	for (style, given, expected) in [
		("opacity:.5", "", "opacity=\".5\""),
		(
			"transform:translate(4px,2px)",
			"scale(2)",
			"\"matrix(1 0 0 1 4 2)\"",
		),
		("transform:translate(50%,0)", "", "\"matrix(1 0 0 1 12 0)\""),
		("scale:3", "scale(2)", "\"matrix(3 0 0 3 0 0) scale(2)\""),
		(
			"transform:scale(2);transform-origin:10px 5px",
			"",
			"\"matrix(2 0 0 2 -10 -5)\"",
		),
		("transform:scale3d(2,3,4)", "", "\"matrix(2 0 0 3 0 0)\""),
	] {
		let ops = svg_ops(&format!(
			"['prop',2,'viewBox','0 0 24 24'],['prop',3,'transform','{given}'],['prop',3,'style','{style}'],"
		));
		let mut app = App::with_ops(&ops, "");
		let markup = svg_markup(&mut app);

		assert!(markup.contains(expected), "{style}: {markup}");
		assert_eq!(app.record.borrow().logs, [""; 0], "{style}");
	}

	let style = "transform:rotate3d(1,1,4deg);transform-box:fill-box;fill:nothing";
	let app = App::with_ops(&svg_ops(&format!("['prop',3,'style','{style}'],")), "");

	assert_eq!(app.record.borrow().logs.len(), 3);
}

/// `viewBox` のあるSVGファイルは、比の違う枠でも引き伸ばさないことを確認する。
#[test]
fn svg_files_keep_their_ratio() {
	let ops = IMAGE.replace("logo.png", "logo.svg");

	for (root, width) in [
		("<!-- <svg> --><svg viewBox='0 0 1 2'>", 20.0),
		(
			"<svg viewBox=\"0 0 1 2\" preserveAspectRatio=\"xMidYMid\">",
			20.0,
		),
		("<svg viewBox='0 0 1 2' preserveAspectRatio='none'>", 40.0),
		("<svg width='10' height='20'>", 40.0),
	] {
		let mut app = App::new();

		app.update_asset("src/logo.svg", root.as_bytes());
		let code = format!("globalThis.__ruvo.commit([{ops}]);");

		app.update(
			vec![common::module("src/App.tsx", &code)],
			"image{width:40px;height:40px}",
		);
		loaded(&mut app, 1, 10.0, 20.0);
		assert_eq!(drawn(&mut app), [(1, width, 40.0)], "{root}");
	}
}

/// 読み込みの成功と失敗が、次のフレームで画像の要素に一度だけ届くことを確認する。
#[test]
fn image_results_reach_the_app() {
	let mut app = App::new();
	let code = "const v = globalThis.__ruvo;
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

	let size = ruvo_platform::Size {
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
		let code = format!("globalThis.__ruvo.commit([{IMAGE}]);");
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
	let code = "const v = globalThis.__ruvo;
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

/// 一つ目の通知で次の要素の番号が再利用されても、前の画像の通知は配らない。
#[test]
fn image_results_follow_the_current_owner() {
	let mut app = App::new();
	let code = "const v = globalThis.__ruvo;
		v.commit([['create',1,'view'],['create',2,'image'],['prop',2,'src','a.png'],
			['insert',1,2,null],['create',3,'image'],['prop',3,'src','b.png'],
			['insert',1,3,null],['create',4,'text'],['text',5,''],['insert',4,5,null],
			['insert',1,4,null],['root',1]]);
		let seen = '';
		v.onEvent((id, type, e) => {
			if (type !== 'load' && type !== 'error') {
				return;
			}

			seen += `${id}:${type}:${e.width};`;
			v.commit([['setText',5,seen]]);

			if (id === 2) {
				v.commit([['remove',3],['create',3,'image'],['prop',3,'src','c.png'],
					['insert',1,3,null]]);
			}
		});";

	app.update(
		vec![common::module("src/App.tsx", code)],
		"image{width:24px;height:24px}",
	);
	loaded(&mut app, 1, 10.0, 20.0);
	loaded(&mut app, 2, 20.0, 20.0);
	assert_eq!(app.texts(), ["2:load:10;"]);
	assert_eq!(app.record.borrow().released_images, [2]);

	loaded(&mut app, 2, 99.0, 20.0);
	loaded(&mut app, 3, 30.0, 20.0);
	assert_eq!(app.texts(), ["2:load:10;3:load:30;"]);
}

/// SVG の差し替え中に届いた前の画像の完了で、表示中の画素を解放しない。
#[test]
fn svg_holds_the_previous_image_until_the_replacement_is_ready() {
	let mut app = App::with_ops(&svg_ops(""), "svg{width:24px;height:24px}");

	loaded(&mut app, 1, 24.0, 24.0);
	assert_eq!(drawn(&mut app), [(1, 24.0, 24.0)]);
	app.update(vec![], "svg{width:48px;height:24px}");
	assert_eq!(app.record.borrow().images.len(), 2);

	loaded(&mut app, 1, 24.0, 24.0);
	assert!(app.record.borrow().released_images.is_empty());
	assert_eq!(drawn(&mut app)[0].0, 1);
	loaded(&mut app, 2, 48.0, 24.0);
	assert_eq!(app.record.borrow().released_images, [1]);
	assert_eq!(drawn(&mut app), [(2, 48.0, 24.0)]);
}

/// JS が頼むと、含まれる素材の中身だけを返す。
#[test]
fn asset_contents_are_returned_to_the_app() {
	let mut app = App::new();

	app.update_asset("src/a.pdf", b"%PDF");
	let code = r#"
		const host = globalThis.__ruvo;

		host.deviceResult = (message) => console.log(JSON.stringify(message));
		host.commit([
			["service", 1, "readAsset", "ruvo-asset:src/a.pdf"],
			["service", 2, "readAsset", "ruvo-asset:src/b.pdf"],
			["service", 3, "readAsset", "/etc/passwd"],
		]);
	"#;

	app.update(vec![common::module("src/App.tsx", code)], "");
	let logs = app.record.borrow().logs.join("\n");

	assert!(logs.contains(r#""value":"JVBERg==""#), "{logs}");
	assert_eq!(logs.matches(r#""error":"io""#).count(), 2, "{logs}");
}

/// 自分で通信する部品にだけ、`http://` を許す設定を伝える。
#[test]
fn native_pages_learn_whether_http_is_allowed() {
	for (view, allow_http, told) in [
		("webView", false, false),
		("webView", true, true),
		("pdf", true, true),
		("map", true, false),
	] {
		let mut app = App::new();
		let code = format!(
			"globalThis.__ruvo.commit([['create',1,'native'],['prop',1,'view','{view}'],
				['prop',1,'data','{{\"instance\":1,\"props\":{{}}}}'],['root',1]]);"
		);

		app.engine.apply_update(ruvo_protocol::Update {
			allow_http,
			reset_state: false,
			full_assets: false,
			rev: 1,
			entry: "src/App.tsx".into(),
			modules: vec![common::module("src/App.tsx", &code)],
			styles: Vec::new(),
			assets: Vec::new(),
			removed: Vec::new(),
		});
		app.engine.frame();

		let overlays = app.record.borrow().overlays.clone();
		let ruvo_platform::OverlayContent::Native { data, .. } = &overlays[0].content else {
			panic!("ネイティブの部品ではない");
		};
		let value: serde_json::Value = serde_json::from_str(data).unwrap();

		assert_eq!(value["allowHttp"] == true, told, "{view} {data}");
		assert_eq!(value["instance"], 1);
	}
}

/// 同じファイルの命令を全要素で共有し、更新時と最後の利用者が離れた後だけ読み直す。
#[test]
fn shared_svg_follows_the_asset_generation() {
	let mut app = App::new();
	let root = "src/App.tsx";
	let users = r#"
		const ops = [['create',1,'view'],['root',1]];
		for (let i = 2; i <= 101; ++i) {
			ops.push(['create',i,'image'],['prop',i,'src','ruvo-asset:logo.svg'],['insert',1,i,null]);
		}
		globalThis.__ruvo.commit(ops);
	"#;

	app.record.borrow_mut().svg_reads = Some(0);
	app.engine.apply_update(ruvo_protocol::Update {
		entry: root.into(),
		modules: vec![common::module(root, users)],
		assets: vec![ruvo_protocol::Asset {
			id: "logo.svg".into(),
			data: b"<svg/>".to_vec(),
		}],
		..Default::default()
	});
	assert_eq!(app.record.borrow().svg_reads, Some(1));
	app.engine.handle(Event::MemoryWarning);
	app.update_asset("logo.svg", b"<svg width='10'/>");
	assert_eq!(app.record.borrow().svg_reads, Some(2));
	app.update_asset("logo.svg", b"<svg width='10'/>");
	assert_eq!(app.record.borrow().svg_reads, Some(2));
	app.update(
		vec![common::module(
			root,
			"globalThis.__ruvo.commit([['remove',1]]);",
		)],
		"",
	);
	app.update(vec![common::module(root, users)], "");
	assert_eq!(app.record.borrow().svg_reads, Some(3));
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}

/// 以前の枠が残った SVG に複数の変更を加えても、再表示時に最後の内容だけを展開する。
#[test]
fn hidden_svg_defers_changed_paths_until_visible() {
	for hidden in [
		"view > view{display:none}",
		"svg{display:none}",
		"svg{visibility:hidden}",
	] {
		let ops = format!(
			"{}, ['create',4,'view'],['insert',4,2,null],['insert',1,4,null]",
			svg_ops("['prop',2,'width',24],['prop',2,'height',24],")
		);
		let mut app = App::with_ops(&ops, "");

		assert_eq!(app.record.borrow().images.len(), 1);
		app.update(vec![], hidden);
		for path in ["M0 0H10V20Z", "M0 0H23V19Z"] {
			let code = format!("globalThis.__ruvo.commit([['prop',3,'d','{path}']]);");

			app.update(vec![common::module("src/App.tsx", &code)], "");
			assert_eq!(app.record.borrow().images.len(), 1, "{hidden}");
		}

		app.engine.handle(Event::MemoryWarning);
		app.update(vec![], "view > view, svg{display:flex;visibility:visible}");
		assert_eq!(app.record.borrow().images.len(), 2, "{hidden}");
		assert!(svg_markup(&mut app).contains("M0 0H23V19Z"));
		assert!(app.errors().is_empty());
	}
}

/// 種類が異なる画像、壊れた base64、許可していない形式はファイルとして開かず、内容も記録しない。
#[test]
fn private_data_urls_are_checked_before_loading() {
	for source in [
		"data:image/jpeg;base64,iVBORw0KGgo=",
		"data:image/png;base64,/9j/",
		"data:image/png;base64,broken!",
		"DATA:text/plain;base64,cHJpdmF0ZQ==",
		"data:image/svg+xml,private",
	] {
		let ops = IMAGE.replace("ruvo-asset:src/logo.png", source);
		let app = App::with_ops(&ops, "");

		assert!(app.record.borrow().images.is_empty());
		assert_eq!(
			app.record.borrow().logs,
			["Cannot load the temporary image"]
		);
	}
}

/// 画像の展開に失敗しても URL や展開側の詳細は記録しない。
#[test]
fn data_urls_use_the_shared_decoder_and_hide_errors() {
	let ops = IMAGE.replace(
		"ruvo-asset:src/logo.png",
		"data:image/png;base64,iVBORw0KGgo=",
	);
	let mut app = App::with_ops(&ops, "");

	assert_eq!(
		app.record.borrow().images,
		[(1, b"\x89PNG\r\n\x1a\n".to_vec())]
	);
	app.engine.handle(Event::ImageLoaded {
		id: 1,
		result: Err("private bytes".to_owned()),
	});
	assert_eq!(
		app.record.borrow().logs,
		["Cannot load the temporary image"]
	);
}
