//! 実際の通信をせず、https の画像を待つ要素と取得の寿命を調べる。

mod common;

use common::{App, module};
use ruvo_platform::{Event, ServiceReply};

/// 親一つと、それぞれ違う URL の画像を用意する。
fn images(count: u64) -> String {
	let mut ops = String::from("['create',1,'view'],['root',1],");

	for n in 2..count + 2 {
		ops += &format!(
			"['create',{n},'image'],['prop',{n},'src','https://example.org/{n}.png'],['insert',1,{n},null],"
		);
	}

	ops
}

/// 最初の変更を反映し、残りはキーを押すたび一組ずつ反映する。
fn app(steps: &[&str]) -> App {
	let mut app = App::new();
	let steps = steps.join("],[");
	let code = format!(
		"const v = globalThis.__ruvo;
		const steps = [[{steps}]];
		v.commit(steps.shift());
		v.onEvent((id, type) => {{
			if (type === 'keydown') {{
				v.commit(steps.shift());
			}}
		}});"
	);

	app.record.borrow_mut().network = true;
	app.update(vec![module("src/App.tsx", &code)], "");
	assert!(app.errors().is_empty());
	app
}

/// 要素をまとめて外してから空いた枠を使う。消えた画像の通信を新たに始めない。
#[test]
fn removing_a_subtree_cancels_only_started_downloads() {
	let ops = images(100) + "['remove',1]";
	let mut app = app(&[&ops, &images(1)]);

	app.engine.handle(Event::MemoryWarning);
	let mut started = app.record.borrow().services.clone();
	let mut cancelled = app.record.borrow().cancelled_services.clone();

	println!(
		"開始 {}、中止 {}、解放 {}",
		started.len(),
		cancelled.len(),
		app.record.borrow().released_images.len()
	);
	assert_eq!(started.len(), 6);
	assert_eq!(app.record.borrow().released_images.len(), 100);

	for index in 0..100 {
		let Some(token) = app.record.borrow().services.get(index).copied() else {
			break;
		};

		app.engine
			.complete_service(token, Ok(ServiceReply::Image(vec![1])));
	}

	println!(
		"応答後の累計開始 {}、展開 {}",
		app.record.borrow().services.len(),
		app.record.borrow().images.len()
	);
	started.sort_unstable();
	cancelled.sort_unstable();
	assert_eq!(cancelled, started);
	assert_eq!(app.record.borrow().services.len(), 6);
	assert!(app.record.borrow().images.is_empty());

	// 破棄した結果はキャッシュにも入らない。
	app.key("x");
	assert_eq!(app.record.borrow().services.len(), 7);
}

/// 同じ URL の一方を消しても、残った画像だけに中身が渡る。再利用とメモリ警告も調べる。
#[test]
fn shared_download_keeps_its_other_owner() {
	let ops = images(2).replace("3.png", "2.png");
	let mut app = app(&[
		&ops,
		"['remove',2]",
		"['prop',3,'src',null],['prop',3,'src','https://example.org/2.png']",
		"['prop',3,'src',null],['prop',3,'src','https://example.org/2.png']",
	]);

	app.key("x");
	assert!(app.record.borrow().cancelled_services.is_empty());
	assert_eq!(app.record.borrow().services.len(), 1);
	let token = app.record.borrow().services[0];

	app.engine
		.complete_service(token, Ok(ServiceReply::Image(vec![42])));
	assert_eq!(app.record.borrow().images, [(2, vec![42])]);
	app.key("x");
	assert_eq!(app.record.borrow().images, [(2, vec![42]), (3, vec![42])]);
	assert_eq!(app.record.borrow().services.len(), 1);
	app.engine.handle(Event::MemoryWarning);
	app.key("x");
	assert_eq!(app.record.borrow().services.len(), 2);
}

/// 取り消し後に同じ URL を頼み直した場合、前の通信の結果は新しい依頼を完了させない。
#[test]
fn late_reply_does_not_complete_a_replacement() {
	let mut app = app(&[
		&images(1),
		"['prop',2,'src','local.png']",
		"['prop',2,'src','https://example.org/2.png']",
	]);
	let first = app.record.borrow().services[0];

	app.key("x");
	assert_eq!(app.record.borrow().cancelled_services, [first]);
	app.key("x");
	let next = app.record.borrow().services[1];

	assert_ne!(first, next);
	app.engine
		.complete_service(first, Ok(ServiceReply::Image(vec![1])));
	assert!(app.record.borrow().images.is_empty());
	app.engine
		.complete_service(next, Ok(ServiceReply::Image(vec![2])));
	assert_eq!(app.record.borrow().images, [(3, vec![2])]);
}

/// 完了通知が来ない中止では、すぐに空き枠を使う。待機中の削除と共有も同時に確かめる。
#[test]
fn cancelled_download_releases_its_slot() {
	let ops = images(9).replace("10.png", "9.png");
	let mut app = app(&[&ops, "['remove',2],['remove',8],['remove',9]"]);
	let first = app.record.borrow().services[0];

	app.key("x");
	assert_eq!(app.record.borrow().cancelled_services, [first]);
	assert_eq!(app.record.borrow().services.len(), 7);
	let next = app.record.borrow().services[6];

	app.engine
		.complete_service(next, Ok(ServiceReply::Image(vec![42])));
	assert_eq!(app.record.borrow().images, [(9, vec![42])]);
	assert_eq!(app.record.borrow().services.len(), 7);
}

/// デスクトップでは中止できない通信も同時実行の枠に数え、届いた中身は捨てる。
#[test]
fn uncancellable_download_drains_before_reusing_its_slot() {
	let mut app = app(&[&images(7), "['remove',2]"]);
	let first = app.record.borrow().services[0];

	app.record.borrow_mut().waits_for_download = true;
	app.key("x");
	assert_eq!(app.record.borrow().services.len(), 6);
	app.engine
		.complete_service(first, Ok(ServiceReply::Image(vec![1])));
	assert_eq!(app.record.borrow().services.len(), 7);
	assert!(app.record.borrow().images.is_empty());
}

/// 作り直す前の画面への応答を新しい画面が受け取っても、最初の画像と紐付けない。
#[test]
fn separate_engines_do_not_reuse_a_download_token() {
	let first = app(&[&images(1)]).record.borrow().services[0];
	let mut app = app(&[&images(1)]);

	app.engine
		.complete_service(first, Ok(ServiceReply::Image(vec![1])));
	assert!(app.record.borrow().images.is_empty());
}
