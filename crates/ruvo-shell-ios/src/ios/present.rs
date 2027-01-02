//! メニューがまだ外れていないために UIKit が断った表示を、閉じ終えた知らせでやり直す。
//!
//! 画面は別に覚えない。開いているシートとダイアログのうち、まだ出ていないものを出し直すので、
//! 取り消された画面は残らない。決まった時間は待たない。退場はやり直さない。

use block2::{DynBlock, RcBlock};
use dispatch2::{DispatchQueue, MainThreadBound};
use objc2::rc::Weak;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, Message};
use objc2_ui_kit::UIViewController;

use super::controller::RootController;
use super::dialog::is_menu;
use super::timing;

/// この画面の上に、UIKit のメニューがまだ残っているか。
pub(super) fn holds_menu(screen: &UIViewController) -> bool {
	screen
		.presentedViewController()
		.is_some_and(|child| is_menu(&child))
}

impl RootController {
	/// 手前の画面の上に出す。出せたかを返す。
	///
	/// 先に断られた画面があるときは、順番を保つため、ここでは出さない。`retried` はやり直しの
	/// 呼び出しで、出し終えたら呼ぶ処理を渡す。
	pub(super) fn present_screen(
		&self,
		screen: &UIViewController,
		animated: bool,
		retried: Option<&DynBlock<dyn Fn()>>,
	) -> bool {
		if retried.is_none() && self.ivars().blocked.get() {
			self.retry_blocked_later();
			return false;
		}

		let top = self.top_screen();

		top.presentViewController_animated_completion(screen, animated, retried);

		// UIKit は、受け付けた表示の親をこの呼び出しの中で設定する。
		let shown = screen.presentingViewController().is_some();

		if !shown && holds_menu(&top) {
			self.ivars().blocked.set(true);
			timing::mark("present refused by menu");
		}

		shown
	}

	/// 完了の知らせの処理を抜けてから、断られた表示をやり直す。
	pub(super) fn retry_blocked_later(&self) {
		if !self.ivars().blocked.get() {
			return;
		}

		let owner = MainThreadBound::new(Weak::from_retained(&self.retain()), self.mtm());

		DispatchQueue::main().exec_async(move || {
			ruvo_host_apple::callback(|| {
				if let Some(mtm) = MainThreadMarker::new()
					&& let Some(owner) = owner.get(mtm).load()
				{
					owner.in_order(Self::present_blocked);
				}
			});
		});
	}

	/// シートを下から順に、その後でダイアログを、一度に一つ出す。
	fn present_blocked(&self) {
		if !self.ivars().blocked.replace(false) {
			return;
		}

		let owner = Weak::from_retained(&self.retain());
		let next = RcBlock::new(move || {
			ruvo_host_apple::callback(|| {
				if let Some(owner) = owner.load() {
					owner.retry_blocked_later();
				}
			});
		});

		// 出し終えた知らせで残りを出すので、印を立てておく。
		if self.has_unpresented_sheet() {
			self.ivars().blocked.set(true);
			self.present_unpresented_sheet(&next);
		} else if let Some(screen) = self.unpresented_dialog() {
			self.present_screen(&screen, true, Some(&next));
		}
	}
}
