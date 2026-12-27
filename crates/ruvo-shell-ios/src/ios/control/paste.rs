//! 許可を尋ねずに貼り付ける、OS のボタン。iOS 16 以降の UIPasteControl を使う。

use std::cell::RefCell;
use std::sync::Arc;

use block2::RcBlock;
use dispatch2::{DispatchQueue, MainThreadBound};
use objc2::rc::{Retained, Weak};
use objc2::runtime::{AnyClass, AnyObject, ProtocolObject};
use objc2::{
	ClassType, DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send,
};
use objc2_core_foundation::CGSize;
use objc2_foundation::{
	NSArray, NSError, NSItemProvider, NSObject, NSObjectProtocol, NSProgress, NSString,
};
use objc2_ui_kit::{UIPasteConfiguration, UIPasteConfigurationSupporting, UIPasteControl, UIView};
use ruvo_platform::{Control, ControlEvent, ControlKind, ControlSupport};

use super::{Change, Moment, Part, measured};
use crate::ios::controller::RootController;

/// 受け取った文字と、その届け先。
struct Ivars {
	controller: Weak<RootController>,
	view: Weak<UIPasteControl>,
	/// 受け付ける種類。UIKit が書き換えることもできる。
	accepts: RefCell<Option<Retained<UIPasteConfiguration>>>,
	/// 受け取って、まだ Engine に渡していない文字。
	pasted: RefCell<Option<String>>,
}

define_class!(
	/// 貼り付けたものを受け取る。
	// SAFETY: NSObject は継承の条件を持たない。Drop も実装していない。
	#[unsafe(super(NSObject))]
	#[thread_kind = MainThreadOnly]
	#[ivars = Ivars]
	struct PasteTarget;

	// SAFETY: 継承した NSObject が各メソッドの条件を満たす。
	unsafe impl NSObjectProtocol for PasteTarget {}

	// SAFETY: 引数と戻り値の型は UIKit の宣言に合わせた。引数は呼び出しの間だけ借りる。
	unsafe impl UIPasteConfigurationSupporting for PasteTarget {
		/// 受け付ける種類。UIKit は、合うものがクリップボードにあるときだけ押せるようにする。
		#[unsafe(method_id(pasteConfiguration))]
		fn accepts(&self) -> Option<Retained<UIPasteConfiguration>> {
			self.ivars().accepts.borrow().clone()
		}

		/// 受け付ける種類を変える。
		#[unsafe(method(setPasteConfiguration:))]
		fn set_accepts(&self, accepts: Option<&UIPasteConfiguration>) {
			*self.ivars().accepts.borrow_mut() = accepts.map(Message::retain);
		}

		/// 貼り付けた。文字として読める最初のものを読む。
		#[unsafe(method(pasteItemProviders:))]
		fn paste(&self, providers: &NSArray<NSItemProvider>) {
			self.load(providers);
		}
	}
);

impl PasteTarget {
	/// 文字を読み始める。読み終えた知らせは任意のスレッドに届くので、メインスレッドへ戻す。
	fn load(&self, providers: &NSArray<NSItemProvider>) {
		let class = NSString::class();
		let provider = providers.iter().find(|provider| {
			// SAFETY: クラスを受け取り BOOL を返す、NSItemProvider の公開されたメソッド。
			unsafe { msg_send![&**provider, canLoadObjectOfClass: class] }
		});
		let Some(provider) = provider else {
			return;
		};
		let this = Arc::new(MainThreadBound::new(
			Weak::from_retained(&self.retain()),
			self.mtm(),
		));
		let loaded = RcBlock::new(move |object: *mut AnyObject, _error: *mut NSError| {
			// SAFETY: 読めたものか nil が、呼び出しの間だけ有効な形で届く。
			let object = unsafe { object.as_ref() };
			let Some(text) = object.and_then(|object| object.downcast_ref::<NSString>()) else {
				return;
			};
			let (this, text) = (this.clone(), text.to_string());

			DispatchQueue::main().exec_async(move || {
				let target = MainThreadMarker::new().and_then(|mtm| this.get(mtm).load());

				if let Some(target) = target {
					target.finish(text);
				}
			});
		});
		// SAFETY: NSString は NSItemProviderReading を満たし、block の引数の型は宣言に合わせた。
		// block は複製して持たれ、別のスレッドへ渡すのは文字と、メインスレッドでしか中身に
		// 触れられない MainThreadBound だけである。
		let _: Option<Retained<NSProgress>> =
			unsafe { msg_send![&*provider, loadObjectOfClass: class, completionHandler: &*loaded] };
	}

	/// 読めた文字を知らせる。その間に部品が消えていれば捨てる。
	fn finish(&self, text: String) {
		let ivars = self.ivars();

		*ivars.pasted.borrow_mut() = Some(text);

		if let Some((controller, view)) = ivars.controller.load().zip(ivars.view.load()) {
			controller.control_moved(&view, Moment::Changed);
		}
	}
}

/// 貼り付けるボタンと、弱く参照される受け手。
pub struct Paste {
	view: Retained<UIPasteControl>,
	target: Retained<PasteTarget>,
}

/// 標準の大きさを返す。iOS 15 では None。文字は OS が端末の言語で入れる。
pub fn supported(mtm: MainThreadMarker) -> Option<ControlSupport> {
	AnyClass::get(c"UIPasteControl")?;

	let size = measured(&UIPasteControl::new(mtm), 0.0, CGSize::new(100.0, 35.0));

	Some(ControlSupport {
		kind: ControlKind::Paste,
		variant: "",
		width: size.width as f32,
		height: size.height as f32,
		options: &[],
	})
}

impl Paste {
	/// ボタンを作る。iOS 15 では None。
	pub fn new(owner: &RootController) -> Option<Self> {
		AnyClass::get(c"UIPasteControl")?;

		let mtm = owner.mtm();
		let view = UIPasteControl::new(mtm);
		// SAFETY: NSString は NSItemProviderReading を満たす。
		let accepts = unsafe {
			UIPasteConfiguration::initWithTypeIdentifiersForAcceptingClass(
				UIPasteConfiguration::alloc(mtm),
				NSString::class(),
			)
		};
		let target = PasteTarget::alloc(mtm).set_ivars(Ivars {
			controller: Weak::from_retained(&owner.retain()),
			view: Weak::from_retained(&view),
			accepts: RefCell::new(Some(accepts)),
			pasted: RefCell::default(),
		});
		// SAFETY: NSObject の init の形と一致する。
		let target: Retained<PasteTarget> = unsafe { msg_send![super(target), init] };

		view.setTarget(Some(ProtocolObject::from_ref(&*target)));

		Some(Self { view, target })
	}
}

impl Part for Paste {
	/// 部品のビュー。
	fn view(&self) -> &UIView {
		&self.view
	}

	/// 見せる値はない。
	fn update(&self, _control: &Control, _change: Change<'_>) {}

	/// 受け取った文字を一度だけ返す。
	fn event(&self) -> Option<ControlEvent> {
		self.target.ivars().pasted.take().map(ControlEvent::Text)
	}
}
