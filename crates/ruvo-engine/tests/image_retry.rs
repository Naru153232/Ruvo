//! 通信の完了とホストの展開結果を別々に返し、古い結果やログの扱いを確かめる。

mod common;

use common::{App, module};
use ruvo_platform::{DeviceError, Event, ServiceReply, Size};

const URL: &str = "https://example.org/test.png";

/// 同じ URL を使う画像を並べ、キーを押すたびに先頭の画像を再指定する。
fn images(url: &str, count: usize) -> App {
	let mut app = App::new();
	let code = format!(
		"const v = globalThis.__ruvo, url = '{url}';
		const ops = [['create',1,'view'], ['root',1]];
		for (let id = 2; id < {count} + 2; id++) {{
			ops.push(['create',id,'image'], ['prop',id,'src',url], ['insert',1,id,null]);
		}}
		v.commit(ops);
		v.onEvent((id, type) => {{
			if (type === 'keydown') {{
				v.commit([['prop',2,'src',null], ['prop',2,'src',url]]);
			}}
		}});"
	);

	app.record.borrow_mut().network = true;
	app.update(vec![module("src/App.tsx", &code)], "");
	assert!(app.errors().is_empty());
	app
}

/// 最後に頼まれた取得の結果を返す。実際の通信はしない。
fn downloaded(app: &mut App, bytes: &[u8]) {
	let token = *app.record.borrow().services.last().unwrap();

	app.engine
		.complete_service(token, Ok(ServiceReply::Image(bytes.to_vec())));
}

/// ホストが展開を受理した後に失敗する。
fn fail(app: &mut App, id: u64, message: &str) {
	app.engine.handle(Event::ImageLoaded {
		id,
		result: Err(message.to_string()),
	});
}

/// 一度失敗した画像は取り直し、修正された中身を再利用する。
#[test]
fn failed_decode_retries_and_keeps_the_replacement() {
	let mut app = images(URL, 1);

	downloaded(&mut app, b"broken");
	fail(&mut app, 1, "bad pixels");
	app.key("x");
	assert_eq!(app.record.borrow().services.len(), 2);
	downloaded(&mut app, b"fixed");
	app.engine.handle(Event::ImageLoaded {
		id: 2,
		result: Ok(Size {
			width: 40.0,
			height: 20.0,
		}),
	});
	app.key("x");
	let record = app.record.borrow();

	assert_eq!(record.services.len(), 2);
	assert_eq!(
		record.images,
		[
			(1, b"broken".to_vec()),
			(2, b"fixed".to_vec()),
			(3, b"fixed".to_vec())
		]
	);
}

/// 同じ世代を複数の画像が使っても、古い世代の失敗で新しい中身を消さない。
#[test]
fn late_failure_of_a_shared_download_keeps_the_new_generation() {
	let mut app = images(URL, 2);

	downloaded(&mut app, b"broken");
	fail(&mut app, 1, "bad pixels");
	app.key("x");
	assert_eq!(app.record.borrow().services.len(), 2);
	downloaded(&mut app, b"fixed");
	fail(&mut app, 2, "late");
	app.key("x");
	let record = app.record.borrow();

	assert_eq!(record.services.len(), 2);
	assert_eq!(record.images.last(), Some(&(4, b"fixed".to_vec())));
}

/// キャッシュから展開中の失敗も、その中身を破棄する。メモリ警告後の失敗は無関係。
#[test]
fn cached_decode_reports_failure_for_its_generation_only() {
	let mut app = images(URL, 2);

	downloaded(&mut app, b"before");
	app.key("x");
	assert_eq!(app.record.borrow().services.len(), 1);
	app.engine.handle(Event::MemoryWarning);
	app.key("x");
	downloaded(&mut app, b"after");
	fail(&mut app, 2, "before warning");
	app.key("x");
	assert_eq!(app.record.borrow().services.len(), 2);
	fail(&mut app, 5, "cached failure");
	app.key("x");
	assert_eq!(app.record.borrow().services.len(), 3);
}

/// 取得・展開のどちらの失敗でも URL の問い合わせやフラグメントをログに残さない。
#[test]
fn download_and_decode_logs_use_the_same_display_name() {
	for suffix in [
		"?key=test-query",
		"?key=test-query#test-fragment",
		"#test-fragment",
	] {
		let source = format!("{URL}{suffix}");
		let mut app = images(&source, 1);
		let token = app.record.borrow().services.first().copied();

		// フラグメントを含む URL は、取得を始める前に断られる。
		if let Some(token) = token {
			app.engine.complete_service(token, Err(DeviceError::Io));
		}

		let ops = format!("['create',1,'image'],['prop',1,'src','{source}'],['root',1]");
		let mut host = App::with_ops(&ops, "");

		fail(&mut host, 1, &format!("could not read {source}"));
		for app in [&app, &host] {
			let record = app.record.borrow();

			assert_eq!(record.logs.len(), 1, "{:?}", record.logs);
			let log = &record.logs[0];

			assert!(log.contains(URL), "{log}");
			assert!(
				!log.contains("test-query") && !log.contains("test-fragment"),
				"{log}"
			);
		}
	}
}
