//! ホストと Engine を破棄したとき、WebSocket の待機が Java 側に相当する参照を手放すかを調べる。

#![cfg(feature = "development")]

use std::net::TcpListener;
use std::rc::Rc;
use std::sync::Arc;

use ruvo_platform::{DeviceError, Lifecycle, LogLevel, ServiceRequest, ServiceSupport};
use ruvo_protocol::{Module, ServerMessage, Update};
use ruvo_shell_android::host::Host;
use ruvo_shell_android::services::{Image, Services};
use ruvo_shell_android::viewport::WindowMetrics;

/// Java のビューへの強参照を、連絡先として渡す参照で代用する。
#[derive(Default)]
struct SocketOs(Arc<()>);

impl Services for SocketOs {
	/// 記録は使わない。
	fn log(&self, _: LogLevel, _: &str) {}

	/// クリップボードは使わない。
	fn read_clipboard(&self) -> Option<String> {
		None
	}

	/// 書き込みにも対応しない。
	fn write_clipboard(&self, _: &str) -> Result<(), DeviceError> {
		Err(DeviceError::Unavailable)
	}

	/// 画像は使わない。
	fn decode_image(&self, _: &[u8]) -> Option<Image> {
		None
	}

	/// WebSocket だけを受け付ける。
	fn service_support(&self) -> ServiceSupport {
		ServiceSupport {
			websocket: true,
			..ServiceSupport::default()
		}
	}

	/// JNI と同じように依頼ごとに強参照を持つ。
	fn start_service(
		&self,
		token: u64,
		request: ServiceRequest,
		_: &str,
	) -> Result<(), DeviceError> {
		let ServiceRequest::Socket(op) = request else {
			return Err(DeviceError::Unavailable);
		};
		let target = self.0.clone();

		ruvo_websocket::start(token, op, move |_| drop(target))
	}

	/// 明示的に取り消した受信は終了まで待たずに外れる。
	fn cancel_service(&self, token: u64) {
		ruvo_websocket::cancel(token);
		assert_eq!(Arc::strong_count(&self.0), 1);
	}
}

/// 接続開始の返事をしないローカルの相手で、受信待ちを確実に作る。
#[test]
fn pending_receive_on_shutdown() {
	let listener = TcpListener::bind("127.0.0.1:0").unwrap();
	let metrics = WindowMetrics {
		width: 100.0,
		height: 100.0,
		density: 1.0,
		bars: [0.0; 4],
		ime_bottom: 0.0,
		dark: false,
		reduced_motion: false,
		font_scale: 1.0,
		high_contrast: false,
		fold: None,
	};
	let service = Rc::new(SocketOs::default());
	let mut host = Host::new(service.clone(), None, &metrics, "ja-JP", || {}).unwrap();
	let code = format!(
		"globalThis.__ruvo.commit([
			['service',1,'socket','open','1','ws://{}/'],
			['service',2,'socket','receive','1'],['service',2,'cancel'],
			['service',3,'socket','receive','1']
		]);",
		listener.local_addr().unwrap()
	);
	let update = ServerMessage::Update(Update {
		rev: 1,
		entry: "src/App.tsx".into(),
		modules: vec![Module {
			id: "src/App.tsx".into(),
			code,
			map: None,
		}],
		allow_http: true,
		..Update::default()
	});

	host.lifecycle(Lifecycle::Active);
	host.receive(&update.to_json());
	assert_eq!(Arc::strong_count(&service.0), 2);
	host.lifecycle(Lifecycle::Inactive);
	host.lifecycle(Lifecycle::Background);
	drop(host);
	assert_eq!(Arc::strong_count(&service.0), 1);
}
