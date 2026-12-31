//! OS に依存しないホストの依頼。開発版でも配布版でも同じコードで調べる。

use std::cell::RefCell;

use ruvo_desktop::{DialogOp, Requests};
use ruvo_platform::Platform;
use ruvo_protocol::{EngineError, EngineMessage};

/// 実際の開発サーバーに接続せず、届いたメッセージだけを記録する。
#[cfg(feature = "development")]
#[derive(Default)]
struct Link(RefCell<Vec<EngineMessage>>);

#[cfg(feature = "development")]
impl Link {
	/// 接続中の記録は CLI に任せる。
	fn is_connected(&self) -> bool {
		true
	}

	/// 送った内容を受け取っておく。
	fn send(&self, message: &EngineMessage) {
		self.0.borrow_mut().push(message.clone());
	}
}

#[derive(Default)]
struct Host {
	pending: RefCell<Requests>,
	#[cfg(feature = "development")]
	connection: Option<Link>,
}

impl Platform for Host {
	ruvo_platform::impl_queued_requests!(pending, connection);
	ruvo_platform::impl_stderr_log!(connection);

	/// 検査用なのでどの OS の機能も使わない。
	fn name(&self) -> &str {
		"test"
	}

	/// 時計を進めない。
	fn now(&self) -> f64 {
		0.0
	}
}

/// 描画は一度にまとめ、取り消しや編集の終了も最後の依頼として伝える。
#[test]
fn queues_only_the_latest_request() {
	let mut host = Host::default();

	host.request_frame();
	host.request_frame();
	host.wake_at(Some(12.0));
	assert_eq!(host.pending.borrow().wake, Some(Some(12.0)));
	host.wake_at(None);
	host.set_text_input(None);

	let requests = host.pending.take();

	assert!(requests.frame);
	assert_eq!(requests.wake, Some(None));
	assert!(matches!(requests.text_input, Some(None)));
	assert!(!host.pending.borrow().frame);
	assert!(host.pending.borrow().wake.is_none());
	assert!(host.pending.borrow().text_input.is_none());
}

/// 診断を消すのは更新が成功したときだけ。配布版には表示も接続もない。
#[test]
fn diagnostics_match_the_host_build() {
	let mut host = Host::default();

	#[cfg(feature = "development")]
	{
		host.connection = Some(Link::default());
	}
	host.send(EngineMessage::Error(EngineError::new("first")));
	host.send(EngineMessage::Error(EngineError::new("second")));

	#[cfg(feature = "development")]
	assert_eq!(host.pending.borrow().update, Some(Err("first".into())));
	#[cfg(not(feature = "development"))]
	assert!(host.pending.borrow().update.is_none());

	host.send(EngineMessage::Applied { rev: 1, ms: 0.0 });
	#[cfg(feature = "development")]
	{
		assert_eq!(host.pending.borrow().update, Some(Ok(())));
		assert_eq!(host.connection.unwrap().0.into_inner().len(), 3);
	}
	#[cfg(not(feature = "development"))]
	assert!(host.pending.borrow().update.is_none());
}

/// 閉じるだけの依頼が警告全体の領域を占めない。
#[test]
fn dialog_queue_entries_fit_in_two_words() {
	assert!(size_of::<DialogOp>() <= 2 * size_of::<usize>());
}
