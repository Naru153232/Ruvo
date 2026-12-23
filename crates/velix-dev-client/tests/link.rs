//! 開発サーバーとの接続を、手元に立てた WebSocket サーバーで確認する。

use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use tungstenite::{Message, WebSocket};
use velix_dev_client::{DevConfig, DevLink, LinkEvent};
use velix_protocol::EngineMessage;

const WAIT: Duration = Duration::from_secs(10);

/// 待ち受けと、そこへつなぐ接続を用意する。
fn start() -> (TcpListener, DevLink, Receiver<LinkEvent>) {
	let listener = TcpListener::bind("127.0.0.1:0").unwrap();
	let authority = listener.local_addr().unwrap().to_string();
	let (tx, rx) = channel();
	let config = DevConfig {
		authority,
		token: "secret".into(),
	};
	let link = DevLink::start(config, "ios", move |event| drop(tx.send(event))).unwrap();

	(listener, link, rx)
}

/// 接続を受け、`hello` の内容を確かめる。
fn accept(listener: &TcpListener) -> WebSocket<TcpStream> {
	let mut socket = tungstenite::accept(listener.accept().unwrap().0).unwrap();
	let hello = socket.read().unwrap().into_text().unwrap();

	assert_eq!(
		EngineMessage::from_json(&hello).unwrap(),
		EngineMessage::hello("secret", "ios")
	);
	socket
}

/// 双方向に送れて、切断後は自動でつなぎ直す。
#[test]
fn exchanges_and_reconnects() {
	let (listener, link, events) = start();
	let mut socket = accept(&listener);

	assert_eq!(events.recv_timeout(WAIT), Ok(LinkEvent::Connected));
	socket.send(Message::text("更新")).unwrap();
	assert_eq!(
		events.recv_timeout(WAIT),
		Ok(LinkEvent::Message("更新".into()))
	);

	let applied = EngineMessage::Applied { rev: 3, ms: 1.5 };

	link.send(&applied);
	let reply = socket.read().unwrap().into_text().unwrap();

	assert_eq!(EngineMessage::from_json(&reply).unwrap(), applied);

	drop(socket);
	assert!(matches!(
		events.recv_timeout(WAIT),
		Ok(LinkEvent::Disconnected(_))
	));
	accept(&listener);
	assert_eq!(events.recv_timeout(WAIT), Ok(LinkEvent::Connected));
}

/// 更新をまとめた描画では最後の版だけを報告し、同じ画面の再描画では重複しない。
#[test]
fn reports_only_the_latest_drawn_revision_once() {
	let (listener, link, events) = start();
	let mut socket = accept(&listener);

	socket.get_mut().set_read_timeout(Some(WAIT)).unwrap();
	assert_eq!(events.recv_timeout(WAIT), Ok(LinkEvent::Connected));
	link.presented();

	for rev in [1, 2] {
		link.send(&EngineMessage::Applied { rev, ms: 0.5 });
	}

	link.presented();
	link.presented();
	link.send(&EngineMessage::Applied { rev: 3, ms: 0.5 });

	for message in [
		EngineMessage::Applied { rev: 1, ms: 0.5 },
		EngineMessage::Applied { rev: 2, ms: 0.5 },
		EngineMessage::Presented { rev: 2 },
		EngineMessage::Applied { rev: 3, ms: 0.5 },
	] {
		let reply = socket.read().unwrap().into_text().unwrap();

		assert_eq!(EngineMessage::from_json(&reply).unwrap(), message);
	}
}

/// 一時停止中はつながず、復帰するとつなぎ直す。
#[test]
fn pauses_and_resumes() {
	let (listener, link, events) = start();
	let mut socket = accept(&listener);

	assert_eq!(events.recv_timeout(WAIT), Ok(LinkEvent::Connected));
	link.pause();
	assert!(matches!(socket.read(), Ok(Message::Close(_)) | Err(_)));
	drop(socket);

	listener.set_nonblocking(true).unwrap();
	std::thread::sleep(Duration::from_millis(600));
	assert!(listener.accept().is_err(), "一時停止中に接続した");
	listener.set_nonblocking(false).unwrap();

	link.resume();
	accept(&listener);
	assert_eq!(events.recv_timeout(WAIT), Ok(LinkEvent::Connected));
}

/// 破棄すると接続が閉じる。
#[test]
fn closes_on_drop() {
	let (listener, link, _events) = start();
	let mut socket = accept(&listener);

	drop(link);
	assert!(matches!(socket.read(), Ok(Message::Close(_)) | Err(_)));
}

/// 返信の待ち時間を短くする区間を何度またいでも、適用と描画の通知順は変わらない。
#[test]
fn receives_updates_after_idle_and_while_active() {
	let (listener, link, events) = start();
	let mut socket = accept(&listener);

	socket.get_mut().set_read_timeout(Some(WAIT)).unwrap();
	assert_eq!(events.recv_timeout(WAIT), Ok(LinkEvent::Connected));

	for rev in 1..=4 {
		if rev == 3 {
			std::thread::sleep(Duration::from_millis(160));
		}

		let label = format!("更新{rev}");

		socket.send(Message::text(label.clone())).unwrap();
		assert_eq!(events.recv_timeout(WAIT), Ok(LinkEvent::Message(label)));
		let applied = EngineMessage::Applied { rev, ms: 0.1 };

		link.send(&applied);
		link.presented();

		for message in [applied, EngineMessage::Presented { rev }] {
			let reply = socket.read().unwrap().into_text().unwrap();

			assert_eq!(EngineMessage::from_json(&reply).unwrap(), message);
		}
	}
}

/// アセットを多く含む大きな更新も受け取れる。
#[test]
fn receives_large_updates() {
	let (listener, _link, events) = start();
	let mut socket = accept(&listener);

	assert_eq!(events.recv_timeout(WAIT), Ok(LinkEvent::Connected));
	let length = 80 << 20;

	socket.send(Message::text("a".repeat(length))).unwrap();

	match events.recv_timeout(WAIT) {
		Ok(LinkEvent::Message(text)) => assert_eq!(text.len(), length),
		other => panic!("受け取れない: {:?}", other.map(|_| "別のイベント")),
	}
}
