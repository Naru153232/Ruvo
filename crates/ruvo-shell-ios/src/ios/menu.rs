//! UIKit の操作と、長押しやダイアログで使うメニューを組み立てる。

use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::{Retained, Weak};
use objc2::{MainThreadMarker, MainThreadOnly, Message};
use objc2_foundation::{NSArray, NSString};
use objc2_ui_kit::{UIAction, UIMenu, UIMenuElement, UIMenuElementAttributes, UIMenuElementState};
use ruvo_platform::{DialogButton, DialogRole};

/// 表示する名前と選択時の処理を UIKit に渡す。処理は項目が解放されるまで使えるようにする。
pub(super) fn action(
	mtm: MainThreadMarker,
	label: &str,
	choose: impl Fn() + 'static,
) -> Retained<UIAction> {
	let chosen = RcBlock::new(move |_: NonNull<UIAction>| choose());

	// SAFETY: block は UIKit がコピーして持ち、メインスレッドで呼ぶ。引数の型は宣言に合わせた。
	unsafe {
		UIAction::actionWithTitle_image_identifier_handler(
			&NSString::from_str(label),
			None,
			None,
			RcBlock::as_ptr(&chosen),
			mtm,
		)
	}
}

/// 項目の順と状態を保ったメニューを作る。閉じた画面を保持しないよう、選択の届け先は弱参照にする。
pub(super) fn build<T: MainThreadOnly + Message + 'static>(
	owner: &T,
	title: &str,
	buttons: &[DialogButton],
	choose: impl Fn(&T, usize) + Copy + 'static,
) -> Retained<UIMenu> {
	let mtm = owner.mtm();
	let mut items: Vec<Retained<UIMenuElement>> = Vec::with_capacity(buttons.len());

	for (index, button) in buttons.iter().enumerate() {
		let target = Weak::from_retained(&owner.retain());
		let item = action(mtm, &button.label, move || {
			if let Some(target) = target.load() {
				choose(&target, index);
			}
		});
		let mut attributes = UIMenuElementAttributes::empty();

		attributes.set(UIMenuElementAttributes::Disabled, button.disabled);
		attributes.set(
			UIMenuElementAttributes::Destructive,
			button.role == DialogRole::Destructive,
		);
		item.setAttributes(attributes);

		if button.checked {
			item.setState(UIMenuElementState::On);
		}

		items.push(item.into_super());
	}

	UIMenu::menuWithTitle_children(
		&NSString::from_str(title),
		&NSArray::from_retained_slice(&items),
		mtm,
	)
}
