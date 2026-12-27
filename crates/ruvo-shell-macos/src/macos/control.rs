//! スイッチや進行状況などを、AppKit の部品で表示する。
//!
//! 値はアプリが持つ。部品が動いたら Engine に知らせ、次の一覧で届いた値に合わせ直す。
//! キーボードの入力先と読み上げは HostView が受け持つので、部品自身はどちらも受けない。

use std::cell::Cell;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, msg_send, sel};
use objc2_app_kit::{
	NSApplication, NSButton, NSColor, NSControl, NSControlSize, NSControlStateValueOff,
	NSControlStateValueOn, NSEventType, NSProgressIndicator, NSProgressIndicatorStyle,
	NSSegmentDistribution, NSSegmentedControl, NSSlider, NSStepper, NSSwitch, NSView,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use ruvo_platform::{Color, Control, ControlEvent, ControlKind, ControlSupport};

use super::view::HostView;

/// 大きいスピナーを使う、枠の辺の長さ。
const LARGE_SPINNER: f64 = 28.0;

/// AppKit の部品。
enum Widget {
	Switch(Retained<NSSwitch>),
	/// チェックボックスとラジオボタン。
	Button(Retained<NSButton>),
	Slider(Retained<NSSlider>),
	Progress(Retained<NSProgressIndicator>),
	Spinner(Retained<NSProgressIndicator>),
	Segments(Retained<NSSegmentedControl>),
	Stepper(Retained<NSStepper>),
}

/// 表示している部品と、最後に反映した値。
pub struct SystemControl {
	widget: Widget,
	last: Option<Control>,
	/// スライダーをつかんでいる間か。
	sliding: Cell<bool>,
}

/// このホストが OS の部品で見せる種類と大きさを返す。AppKit にないページの点は載せない。
pub fn supported(mtm: MainThreadMarker) -> Vec<ControlSupport> {
	let entry = |kind, stretches: bool, options| {
		let natural = make(kind, mtm).map_or(NSSize::ZERO, |widget| natural(widget.view()));

		ControlSupport {
			kind,
			variant: "",
			width: if stretches { 0.0 } else { natural.width as f32 },
			height: natural.height as f32,
			options,
		}
	};

	vec![
		entry(ControlKind::Switch, false, &[]),
		entry(ControlKind::Checkbox, false, &[]),
		entry(ControlKind::Radio, false, &[]),
		entry(ControlKind::Slider, true, &["tint"]),
		entry(ControlKind::Progress, true, &["indeterminate"]),
		ControlSupport {
			kind: ControlKind::Spinner,
			variant: "",
			width: 0.0,
			height: 0.0,
			options: &[],
		},
		entry(ControlKind::Segments, true, &["tint"]),
		entry(ControlKind::Stepper, false, &[]),
	]
}

/// 部品が決めている大きさ。決めていない向きは 0。
fn natural(view: &NSView) -> NSSize {
	let size = view.intrinsicContentSize();

	NSSize::new(size.width.max(0.0), size.height.max(0.0))
}

/// 部品を作る。AppKit にない種類なら None。
fn make(kind: ControlKind, mtm: MainThreadMarker) -> Option<Widget> {
	let empty = NSString::new();

	Some(match kind {
		ControlKind::Switch => Widget::Switch(NSSwitch::new(mtm)),
		// SAFETY: 相手も操作もまだ渡さない。
		ControlKind::Checkbox => Widget::Button(unsafe {
			NSButton::checkboxWithTitle_target_action(&empty, None, None, mtm)
		}),
		// SAFETY: 上と同じ。
		ControlKind::Radio => Widget::Button(unsafe {
			NSButton::radioButtonWithTitle_target_action(&empty, None, None, mtm)
		}),
		ControlKind::Slider => Widget::Slider(NSSlider::new(mtm)),
		ControlKind::Progress | ControlKind::Spinner => {
			let view = NSProgressIndicator::new(mtm);

			view.setMinValue(0.0);
			view.setMaxValue(1.0);

			if kind == ControlKind::Spinner {
				view.setStyle(NSProgressIndicatorStyle::Spinning);
				view.setIndeterminate(true);
				Widget::Spinner(view)
			} else {
				Widget::Progress(view)
			}
		}
		ControlKind::Segments => {
			let view = NSSegmentedControl::new(mtm);

			view.setSegmentDistribution(NSSegmentDistribution::FillEqually);
			Widget::Segments(view)
		}
		ControlKind::Stepper => {
			let view = NSStepper::new(mtm);

			view.setValueWraps(false);
			Widget::Stepper(view)
		}
		_ => return None,
	})
}

/// 色を AppKit の色にする。
pub(super) fn ns_color(color: Option<Color>) -> Option<Retained<NSColor>> {
	color.map(|color| {
		NSColor::colorWithSRGBRed_green_blue_alpha(
			f64::from(color.r),
			f64::from(color.g),
			f64::from(color.b),
			f64::from(color.a),
		)
	})
}

impl Widget {
	/// 部品のビュー。
	fn view(&self) -> &NSView {
		match self {
			Self::Switch(view) => view,
			Self::Button(view) => view,
			Self::Slider(view) => view,
			Self::Progress(view) | Self::Spinner(view) => view,
			Self::Segments(view) => view,
			Self::Stepper(view) => view,
		}
	}

	/// 操作を受ける部品なら返す。
	fn control(&self) -> Option<&NSControl> {
		match self {
			Self::Switch(view) => Some(view),
			Self::Button(view) => Some(view),
			Self::Slider(view) => Some(view),
			Self::Segments(view) => Some(view),
			Self::Stepper(view) => Some(view),
			Self::Progress(_) | Self::Spinner(_) => None,
		}
	}
}

impl SystemControl {
	/// 部品を作り、操作を `owner` に知らせるようにする。AppKit にない種類なら None。
	pub fn create(owner: &HostView, kind: ControlKind) -> Option<Self> {
		let widget = make(kind, owner.mtm())?;

		if let Some(control) = widget.control() {
			// SAFETY: HostView は同じ形のメソッドを持つ。NSControl は相手を保持しないが、
			// 部品は HostView の中だけにあり、先に破棄される。
			unsafe {
				control.setTarget(Some(owner));
				control.setAction(Some(sel!(ruvoControlChanged:)));
			}
			control.setContinuous(true);
			control.setRefusesFirstResponder(true);
		}

		// SAFETY: NSAccessibility の公開されたプロパティで、真偽値だけを渡す。
		let _: () = unsafe { msg_send![widget.view(), setAccessibilityElement: false] };

		Some(Self {
			widget,
			last: None,
			sliding: Cell::new(false),
		})
	}

	/// 部品のビュー。
	pub fn view(&self) -> &NSView {
		self.widget.view()
	}

	/// 操作を知らせてきた相手が、この部品か。
	pub fn is(&self, sender: &AnyObject) -> bool {
		let view: &AnyObject = self.view();

		std::ptr::eq(view, sender)
	}

	/// 値と見た目を合わせる。前と同じでも、利用者が動かした後は値がずれているので確かめる。
	pub fn update(&mut self, control: &Control) {
		let first = self.last.is_none();
		let last = self.last.as_ref();
		let state = if control.is_on() {
			NSControlStateValueOn
		} else {
			NSControlStateValueOff
		};
		let value = f64::from(control.value.unwrap_or_default());

		// 使えない部品は AppKit が薄く描くので、Ruvo の薄さを重ねない。
		self.view().setAlphaValue(if control.disabled {
			1.0
		} else {
			f64::from(control.opacity)
		});

		if let Some(target) = self.widget.control()
			&& target.isEnabled() == control.disabled
		{
			target.setEnabled(!control.disabled);
		}

		match &self.widget {
			Widget::Switch(view) => {
				if view.state() != state {
					if first {
						view.setState(state);
					} else {
						// SAFETY: animator は同じメソッドを受ける代理を返し、動きを付けて反映する。
						unsafe {
							let animated: Retained<NSSwitch> = msg_send![view, animator];

							animated.setState(state);
						}
					}
				}
			}
			Widget::Button(view) => {
				if view.state() != state {
					view.setState(state);
				}
			}
			Widget::Slider(view) => {
				if last.is_none_or(|last| last.tint != control.tint) {
					view.setTrackFillColor(ns_color(control.tint).as_deref());
				}

				// つかんでいる間は、刻みに丸めた値で引き戻さない。
				if !self.sliding.get() && view.doubleValue() != value {
					view.setDoubleValue(value);
				}
			}
			Widget::Progress(view) => {
				let endless = control.value.is_none();

				if first || view.isIndeterminate() != endless {
					view.setIndeterminate(endless);

					// SAFETY: 引数は使われないので nil でよい。
					unsafe {
						if endless {
							view.startAnimation(None);
						} else {
							view.stopAnimation(None);
						}
					}
				}

				if !endless && view.doubleValue() != value {
					view.setDoubleValue(value);
				}
			}
			Widget::Spinner(view) => {
				if first {
					// SAFETY: 引数は使われないので nil でよい。
					unsafe { view.startAnimation(None) };
				}
			}
			Widget::Segments(view) => {
				if last.is_none_or(|last| last.items != control.items) {
					view.setSegmentCount(control.items.len() as isize);

					for (at, label) in control.items.iter().enumerate() {
						view.setLabel_forSegment(&NSString::from_str(label), at as isize);
					}
				}

				if last.is_none_or(|last| last.tint != control.tint) {
					view.setSelectedSegmentBezelColor(ns_color(control.tint).as_deref());
				}

				let index = control.value.map_or(-1, |value| value as isize);

				if view.selectedSegment() != index {
					view.setSelectedSegment(index);
				}
			}
			Widget::Stepper(view) => {
				// 押した向きだけを知らせるため、部品の値はいつも 0 に戻す。
				view.setMinValue(if control.at_min { 0.0 } else { -1.0 });
				view.setMaxValue(if control.at_max { 0.0 } else { 1.0 });
				view.setDoubleValue(0.0);
			}
		}

		self.last = Some(control.clone());
	}

	/// 切り抜きのビューの中の `frame` に置く。大きさの決まった部品は中央に置く。
	pub fn place(&self, frame: NSRect) {
		if let Widget::Spinner(view) = &self.widget {
			let large = frame.size.width.min(frame.size.height) >= LARGE_SPINNER;

			view.setControlSize(if large {
				NSControlSize::Regular
			} else {
				NSControlSize::Small
			});
		}

		let natural = natural(self.view());
		let fixed = |own: f64, given: f64| if own > 0.0 { own } else { given };
		let size = match &self.widget {
			Widget::Switch(_) | Widget::Button(_) | Widget::Stepper(_) | Widget::Spinner(_) => {
				NSSize::new(
					fixed(natural.width, frame.size.width),
					fixed(natural.height, frame.size.height),
				)
			}
			Widget::Slider(_) | Widget::Progress(_) | Widget::Segments(_) => {
				NSSize::new(frame.size.width, fixed(natural.height, frame.size.height))
			}
		};

		self.view().setFrame(NSRect::new(
			NSPoint::new(
				frame.origin.x + (frame.size.width - size.width) / 2.0,
				frame.origin.y + (frame.size.height - size.height) / 2.0,
			),
			size,
		));
	}

	/// 利用者の操作を、Engine に渡す順に並べて返す。
	pub fn moved(&self, mtm: MainThreadMarker) -> Vec<ControlEvent> {
		let value = match &self.widget {
			Widget::Switch(view) => f64::from(u8::from(view.state() == NSControlStateValueOn)),
			Widget::Button(view) => f64::from(u8::from(view.state() == NSControlStateValueOn)),
			Widget::Slider(view) => view.doubleValue(),
			Widget::Segments(view) => view.selectedSegment() as f64,
			Widget::Stepper(view) => {
				let by = view.doubleValue();

				view.setDoubleValue(0.0);
				by
			}
			Widget::Progress(_) | Widget::Spinner(_) => return Vec::new(),
		};
		let change = ControlEvent::Change(value as f32);

		if !matches!(self.widget, Widget::Slider(_)) {
			return vec![change];
		}

		// NSSlider は始めと終わりを分けて知らせないので、処理中のマウスの操作で見分ける。
		let held = NSApplication::sharedApplication(mtm)
			.currentEvent()
			.is_some_and(|event| {
				let kind = event.r#type();

				kind == NSEventType::LeftMouseDown || kind == NSEventType::LeftMouseDragged
			});
		let mut events = Vec::new();

		if !self.sliding.replace(held) {
			events.push(ControlEvent::Start);
		}

		events.push(change);

		if !held {
			events.push(ControlEvent::End);
		}

		events
	}
}

impl HostView {
	/// 動いた部品を探し、要素の番号と値を Engine に知らせる。
	pub(super) fn control_moved(&self, sender: &AnyObject) {
		let found = self
			.ivars()
			.overlays
			.borrow()
			.find_control(sender, self.mtm());
		let Some((node, events)) = found else {
			return;
		};

		self.drive(|host| {
			for event in events {
				host.engine.control_event(node, event);
			}
		});
	}
}
