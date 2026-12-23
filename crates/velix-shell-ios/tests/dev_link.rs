//! 開発サーバーとの接続を、手元に立てた WebSocket サーバーで確認する。

use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use tungstenite::{Message, WebSocket};
use velix_protocol::EngineMessage;
use velix_shell_ios::config::DevConfig;
use velix_shell_ios::dev_link::{DevLink, LinkEvent};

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
