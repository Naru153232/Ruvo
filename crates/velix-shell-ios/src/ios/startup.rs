//! Engine と開発サーバーへの接続を始める。
//!
//! 主な機能
//! - 接続情報の読み取り
//! - 通信用のスレッドからメインスレッドへの受け渡し
//! - 画面の更新に合わせた描画の準備
//! - 表示できるものがない間の説明の表示

use std::rc::Rc;
use std::sync::Arc;

use dispatch2::{DispatchQueue, MainThreadBound};
use objc2::rc::Weak;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, Message, sel};
use objc2_foundation::{NSRunLoop, NSRunLoopCommonModes};
use objc2_quartz_core::CADisplayLink;
use velix_platform::{Event, Viewport};
use velix_protocol::ServerMessage;
use velix_shell_ios::config::DevConfig;
use velix_shell_ios::dev_link::{DevLink, LinkEvent};

use super::controller::RootController;
use super::host::Host;

impl RootController {
	/// Engine を作り、開発サーバーにつなぐ。失敗しても、画面の大きさが変わるたびに
	/// やり直すことはしない。
	pub fn start(&self, viewport: Viewport) {
		if self.ivars().display_link.borrow().is_some() {
			return;
		}
		self.start_display_link();
		let link = match self.connect() {
			Ok(link) => Some(Rc::new(link)),
			Err(message) => {
				self.show_status(Some(&message));
				None
			}
		};
		match Host::new(viewport, link.clone()) {
			Ok(host) => {
				*self.ivars().host.borrow_mut() = Some(host);
				*self.ivars().link.borrow_mut() = link;
				let state = self.ivars().lifecycle.get();
				self.drive(|host| host.engine.handle(Event::Lifecycle(state)));
			}
			Err(error) => {
				self.show_status(Some(&format!("Engineを起動できません: {}", error.message)));
			}
		}
	}

	/// 画面更新の通知を、止めた状態で用意する。
	fn start_display_link(&self) {
		// SAFETY: tick: は CADisplayLink を1つ受け取る、このクラスのメソッドである。
		let link = unsafe { CADisplayLink::displayLinkWithTarget_selector(self, sel!(tick:)) };
		link.setPaused(true);
		// SAFETY: メインスレッドの実行ループに登録する。定数の参照は変更されない。
		unsafe { link.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes) };
		*self.ivars().display_link.borrow_mut() = Some(link);
	}

	/// 開発サーバーへの接続を始める。
	fn connect(&self) -> Result<DevLink, String> {
		let config = DevConfig::read(|name| std::env::var(name).ok()).map_err(|e| e.to_string())?;
		self.show_status(Some("開発サーバーに接続しています…"));
		// 別スレッドには弱参照だけを渡し、使うのも解放するのもメインスレッドに限る。
		let controller = Weak::from_retained(&self.retain());
		let controller = Arc::new(MainThreadBound::new(controller, self.mtm()));
		DevLink::start(config, "ios", move |event| {
			let controller = controller.clone();
			DispatchQueue::main().exec_async(move || {
				let mtm = MainThreadMarker::new().expect("メインキューの処理");
				if let Some(controller) = controller.get(mtm).load() {
					controller.link_event(event);
				}
			});
		})
		.map_err(|e| format!("通信を始められません: {e}"))
	}

	/// 接続の状態と、届いたメッセージを処理する。
	fn link_event(&self, event: LinkEvent) {
		match event {
			LinkEvent::Connected => {
				if self.text_view().has_status() {
					self.show_status(Some(
						"最初の画面を待っています…\nエラーがあればターミナルに表示されます",
					));
				}
			}
			LinkEvent::Message(json) => match ServerMessage::from_json(&json) {
				Ok(ServerMessage::Update(update)) => {
					self.show_status(None);
					self.drive(|host| host.engine.apply_update(update));
				}
				Ok(ServerMessage::Diagnostic { message }) => self.show_status(message.as_deref()),
				Err(error) => eprintln!("開発サーバーの応答を読み取れません。{error}"),
			},
			// 一度でも表示していれば、つなぎ直す間もその画面を保つ。
			LinkEvent::Disconnected(reason) => {
				eprintln!("[warn] 開発サーバーと切れました: {reason}");
			}
		}
	}

	/// 説明を中央に表示する。`None` で消す。
	fn show_status(&self, message: Option<&str>) {
		self.text_view().set_status(message);
	}
}
