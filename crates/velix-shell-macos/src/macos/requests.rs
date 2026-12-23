//! Engine の処理が終わった後に、依頼を AppKit へ反映する。
//!
//! 主な機能
//! - 次の描画と、指定時刻の呼び出しの予約
//! - IME とカーソルへの変更の通知
//! - 画像の読み込み結果の返答

use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::{Retained, Weak};
use objc2::{DefinedClass, Message};
use objc2_foundation::{NSRunLoop, NSRunLoopCommonModes, NSTimer};
use velix_platform::{Event, Lifecycle, Platform, Time};

use super::cursor;
use super::host::Host;
use super::platform::Requests;
use super::surface;
use super::view::HostView;

/// 画面更新の通知を使えない macOS で、描く間隔（秒）。
const FRAME: f64 = 1.0 / 60.0;

impl HostView {
	/// Engine に処理をさせ、その間に出た依頼を反映する。Engine がなければ `None`。
	pub fn drive<R>(&self, action: impl FnOnce(&mut Host) -> R) -> Option<R> {
		let (result, requests) = {
			let mut host = self.ivars().host.borrow_mut();
			let host = host.as_mut()?;
			(action(host), host.take_requests())
		};
		self.apply_requests(requests);
		Some(result)
	}

	/// ホストを借りていない間に画面を更新し、画像への返答で生じた依頼も順に処理する。
	fn apply_requests(&self, mut requests: Requests) {
		loop {
			// ここからは AppKit が Engine を読み返してもよい。
			if let Some(time) = requests.wake {
				self.schedule_wake(time);
			}
			if let Some(input) = requests.text_input {
				self.set_input(input);
			}
			self.sync_marked_text();
			if let Some(cursor) = requests.cursor {
				self.ivars().cursor.set(cursor);
				cursor::native(cursor).set();
			}
			match requests.update {
				Some(Ok(())) => self.show_status(None),
				Some(Err(reason)) => self.show_error(&reason),
				None => {}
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
				let result = Err("macOS ではまだ画像を読み込めません".to_owned());
				host.engine.handle(Event::ImageLoaded { id, result });
			}
			requests = host.take_requests();
		}
	}

	/// 次の画面更新で描く。背面では描かず、前面に戻ったときに描く。
	pub fn request_frame(&self) {
		let ivars = self.ivars();
		if ivars.lifecycle.get() == Lifecycle::Background {
			return;
		}
		if let Some(link) = &*ivars.display_link.borrow() {
			link.setPaused(false);
			return;
		}
		if ivars.frame_timer.borrow().is_none() {
			*ivars.frame_timer.borrow_mut() = Some(self.timer(FRAME, Self::draw));
		}
	}

	/// 今の画面を描いて表示する。続きが必要なら、Engine の依頼で次の描画が決まる。
	pub fn draw(&self) {
		let ivars = self.ivars();
		if let Some(link) = &*ivars.display_link.borrow() {
			link.setPaused(true);
		}
		if let Some(timer) = ivars.frame_timer.take() {
			timer.invalidate();
		}
		if let Some(image) = self.drive(Host::draw).flatten() {
			if let Some(layer) = self.layer() {
				surface::present(&layer, &image);
			}
			*ivars.image.borrow_mut() = Some(image);
			self.sync_accessibility();
		}
	}

	/// 指定した時刻に Engine を起こす。前の予約は取り消す。
	fn schedule_wake(&self, time: Option<Time>) {
		if let Some(timer) = self.ivars().wake.take() {
			timer.invalidate();
		}
		let Some(time) = time else {
			return;
		};
		let mut now = time;
		if let Some(host) = self.ivars().host.borrow_mut().as_mut() {
			now = host.engine.platform_mut().now();
		}
		let timer = self.timer((time - now).max(0.0) / 1000.0, |view| {
			view.drive(|host| host.engine.handle(Event::Wake));
		});
		*self.ivars().wake.borrow_mut() = Some(timer);
	}

	/// 1回だけ動くタイマーを始める。メニューの表示中やウィンドウの大きさの変更中も動く。
	fn timer(&self, delay: f64, action: impl Fn(&Self) + 'static) -> Retained<NSTimer> {
		let view = Weak::from_retained(&self.retain());
		let block = RcBlock::new(move |_timer: NonNull<NSTimer>| {
			if let Some(view) = view.load() {
				action(&view);
			}
		});
		// SAFETY: タイマーはメインスレッドの実行ループに登録され、block もそこだけで動く。
		// 実行ループのモードは、AppKit が用意する定数で変更されない。
		unsafe {
			let timer = NSTimer::timerWithTimeInterval_repeats_block(delay, false, &block);
			NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
			timer
		}
	}
}
