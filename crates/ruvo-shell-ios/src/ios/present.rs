//! メニューが閉じる途中で UIKit が受け付けなかった表示と退場を、閉じ終えた知らせでやり直す。
//!
//! まず普段どおりに依頼し、受け付けられなかったときだけ覚える。決まった時間は待たない。

use block2::{DynBlock, RcBlock};
use dispatch2::{DispatchQueue, MainThreadBound};
use objc2::rc::{Retained, Weak};
use objc2::{DefinedClass, MainThreadOnly, Message};
use objc2_ui_kit::UIViewController;

use super::controller::RootController;
use super::dialog::is_menu;
use super::timing;

/// やり直しを待つ依頼。
pub struct Pending {
	screen: Retained<UIViewController>,
	request: Request,
}

enum Request {
	Present(bool),
	Dismiss(Option<RcBlock<dyn Fn()>>),
}

/// この画面の上で、UIKit のメニューがまだ外れていないか。
pub(super) fn holds_menu(screen: &UIViewController) -> bool {
	screen
		.presentedViewController()
		.is_some_and(|child| is_menu(&child))
}

impl RootController {
	/// 手前の画面の上に出す。先に待っている表示があれば、順番を保って後ろに並べる。
	pub(super) fn present_screen(&self, screen: &UIViewController, animated: bool) {
		let waiting = self
			.ivars()
			.deferred
			.borrow()
			.iter()
			.any(|pending| matches!(pending.request, Request::Present(_)));

		if !waiting {
			let top = self.top_screen();

			top.presentViewController_animated_completion(screen, animated, None);

			// UIKit は、受け付けた表示の親をこの呼び出しの中で設定する。
			if screen.presentingViewController().is_some() || !holds_menu(&top) {
				return;
			}
		}

		timing::mark("present deferred by menu");
		self.ivars().deferred.borrow_mut().push(Pending {
			screen: screen.retain(),
			request: Request::Present(animated),
		});
	}

	/// UIKit が退場を始めなかった画面を覚える。
	pub(super) fn defer_dismiss(
		&self,
		screen: &UIViewController,
		done: Option<&DynBlock<dyn Fn()>>,
	) {
		timing::mark("dismiss deferred by menu");
		self.ivars().deferred.borrow_mut().push(Pending {
			screen: screen.retain(),
			request: Request::Dismiss(done.map(|done| done.copy())),
		});
	}

	/// 出す前に不要になった表示を取り消す。待っていたときは `true`。
	pub(super) fn cancel_present(&self, screen: &UIViewController) -> bool {
		let mut deferred = self.ivars().deferred.borrow_mut();
		let before = deferred.len();

		deferred.retain(|pending| {
			!(matches!(pending.request, Request::Present(_))
				&& std::ptr::eq(&*pending.screen, screen))
		});

		deferred.len() != before
	}

	/// 完了の知らせの処理を抜けてから、待っている依頼をやり直す。
	pub(super) fn retry_deferred_later(&self) {
		if self.ivars().deferred.borrow().is_empty() {
			return;
		}

		let owner = MainThreadBound::new(Weak::from_retained(&self.retain()), self.mtm());

		DispatchQueue::main().exec_async(move || {
			ruvo_host_apple::callback(|| {
				if let Some(mtm) = objc2::MainThreadMarker::new()
					&& let Some(owner) = owner.get(mtm).load()
				{
					owner.retry_deferred();
				}
			});
		});
	}

	/// 届いた順にやり直す。まだ受け付けられなければ、もう一度待つ。
	fn retry_deferred(&self) {
		// UIKit の呼び出しから戻ってくる処理があるので、先に取り出す。
		let waiting = std::mem::take(&mut *self.ivars().deferred.borrow_mut());

		for Pending { screen, request } in waiting {
			match request {
				Request::Present(animated) => {
					if screen.presentingViewController().is_none() {
						self.present_screen(&screen, animated);
					}
				}
				Request::Dismiss(done) => {
					if screen.presentingViewController().is_some() && !screen.isBeingDismissed() {
						screen.dismissViewControllerAnimated_completion(true, done.as_deref());
					}
				}
			}
		}
	}
}
