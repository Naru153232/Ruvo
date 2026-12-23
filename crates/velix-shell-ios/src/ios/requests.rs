//! Engine の処理が終わった後に、依頼を UIKit へ反映する。
//!
//! 主な機能
//! - 次の描画と、指定時刻の呼び出しの予約
//! - キーボードの表示と、IME への変更の通知
//! - 画像の読み込み結果の返答

use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::Weak;
use objc2::{DefinedClass, Message};
use objc2_foundation::NSTimer;
use velix_platform::{Event, Lifecycle, Platform, Time};

use super::controller::RootController;
use super::host::Host;
use super::platform::Requests;

impl RootController {
	/// Engine に処理をさせ、その間に出た依頼を反映する。Engine がなければ何もしない。
	pub fn drive(&self, action: impl FnOnce(&mut Host)) {
		let requests = {
			let mut host = self.ivars().host.borrow_mut();
			let Some(host) = host.as_mut() else {
				return;
			};
			action(host);
			host.take_requests()
		};
		self.apply_requests(requests);
	}

	/// ホストを借りていない間に画面を更新し、画像への返答で生じた依頼も順に処理する。
	fn apply_requests(&self, mut requests: Requests) {
		loop {
			// ここからは UIKit が Engine を読み返してもよい。
			if let Some(time) = requests.wake {
				self.schedule_wake(time);
			}
			if let Some(input) = requests.text_input {
				self.text_view().set_input(input);
				if input.is_none() {
					// 物理キーボードの入力を受け続ける。
					self.becomeFirstResponder();
				}
			}
			if requests.text_changed {
				self.text_view().notify_changed();
			}
			if let Some(result) = requests.update {
				self.text_view()
					.set_status(result.as_ref().err().map(String::as_str));
			}
			if requests.frame {
				self.request_frame();
			}
			if requests.images.is_empty() {
				break;
			}
			let mut host = self.ivars().host.borrow_mut();
			let Some(host) = host.as_mut() else {
				break;
			};
			for id in requests.images {
				let result = Err("iOS ではまだ画像を読み込めません".to_owned());
				host.engine.handle(Event::ImageLoaded { id, result });
			}
			requests = host.take_requests();
		}
	}

	/// イベントを1つ Engine に渡す。
	pub fn send(&self, event: Event) {
		self.drive(|host| {
			host.engine.handle(event);
		});
	}

	/// 次の画面更新で描く。背面では描かず、前面に戻ったときに描く。
	pub fn request_frame(&self) {
		if self.ivars().lifecycle.get() == Lifecycle::Background {
			return;
		}
		if let Some(link) = &*self.ivars().display_link.borrow() {
			link.setPaused(false);
		}
	}

	/// 指定した時刻に Engine を起こす。前の予約は取り消す。
	fn schedule_wake(&self, time: Option<Time>) {
		let previous = self.ivars().wake.borrow_mut().take();
		if let Some(timer) = previous {
			timer.invalidate();
		}
		let Some(time) = time else {
			return;
		};
		let mut now = time;
		if let Some(host) = self.ivars().host.borrow_mut().as_mut() {
			now = host.engine.platform_mut().now();
		}
		let controller = Weak::from_retained(&self.retain());
		let block = RcBlock::new(move |_timer: NonNull<NSTimer>| {
			if let Some(controller) = controller.load() {
				controller.send(Event::Wake);
			}
		});
		let delay = (time - now).max(0.0) / 1000.0;
		// SAFETY: タイマーはメインスレッドの実行ループに登録され、block もそこだけで動く。
		let timer =
			unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(delay, false, &block) };
		*self.ivars().wake.borrow_mut() = Some(timer);
	}
}
