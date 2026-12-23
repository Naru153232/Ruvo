//! 表示できるものがない間の説明を担当する。
//!
//! 主な機能
//! - 接続の状況と、最初の画面を出せない理由の表示
//!
//! アプリの画面を一度でも表示したら、もう使わない。

use objc2::{DefinedClass, MainThreadOnly};
use objc2_app_kit::{NSAutoresizingMaskOptions, NSColor, NSTextAlignment, NSTextField};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use super::view::HostView;

/// 説明の左右の余白と高さ。
const MARGIN: f64 = 24.0;
const HEIGHT: f64 = 160.0;

impl HostView {
	/// 説明を中央に表示する。`None` で消し、以後は表示しない。
	pub fn show_status(&self, message: Option<&str>) {
		let mut status = self.ivars().status.borrow_mut();
		let Some(message) = message else {
			if let Some(label) = status.take() {
				label.removeFromSuperview();
			}
			self.ivars().shown.set(true);
			return;
		};
		if self.ivars().shown.get() {
			return;
		}
		let label = status.get_or_insert_with(|| {
			let label = NSTextField::wrappingLabelWithString(&NSString::new(), self.mtm());
			let size = self.bounds().size;
			label.setFrame(NSRect::new(
				NSPoint::new(MARGIN, (size.height - HEIGHT) / 2.0),
				NSSize::new((size.width - MARGIN * 2.0).max(0.0), HEIGHT),
			));
			label.setAutoresizingMask(
				NSAutoresizingMaskOptions::ViewWidthSizable
					| NSAutoresizingMaskOptions::ViewMinYMargin
					| NSAutoresizingMaskOptions::ViewMaxYMargin,
			);
			label.setAlignment(NSTextAlignment::Center);
			label.setTextColor(Some(&NSColor::secondaryLabelColor()));
			self.addSubview(&label);
			label
		});
		label.setStringValue(&NSString::from_str(message));
	}
}
