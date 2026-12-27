//! スイッチや進行状況などを、UIKit の部品で表示する。
//!
//! 値はアプリが持つ。部品が動いたら Engine に知らせ、次の一覧で届いた値に合わせ直す。
//! 読み上げは描画面の代理要素が受け持つので、部品自身は支援技術に見せない。

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, Message, msg_send, sel};
use objc2_core_foundation::{CGAffineTransform, CGPoint, CGRect, CGSize};
use objc2_foundation::NSString;
use objc2_ui_kit::{
	UIActivityIndicatorView, UIActivityIndicatorViewStyle, UIColor, UIControl, UIControlEvents,
	UIPageControl, UIProgressView, UISegmentedControl, UISlider, UIStepper, UISwitch, UIView,
};
use ruvo_platform::{
	Color, Control, ControlEvent, ControlKind, ControlSupport, NodeId, OverlayContent,
};

use super::controller::RootController;

/// 大きいスピナーを使う、枠の辺の長さ。
const LARGE_SPINNER: f64 = 30.0;

/// UIKit の部品。
enum Widget {
	Switch(Retained<UISwitch>),
	Slider(Retained<UISlider>),
	Progress(Retained<UIProgressView>),
	Spinner(Retained<UIActivityIndicatorView>),
	Segments(Retained<UISegmentedControl>),
	Stepper(Retained<UIStepper>),
	Pages(Retained<UIPageControl>),
}

/// 表示している部品と、最後に反映した値。
pub struct SystemControl {
	widget: Widget,
	last: Option<Control>,
}

/// このホストが OS の部品で見せる種類と大きさを返す。UIKit にないものは載せない。
pub fn supported(mtm: MainThreadMarker) -> Vec<ControlSupport> {
	let height = |view: &UIView| view.intrinsicContentSize().height as f32;
	let entry = |kind, width, height, colors| ControlSupport {
		kind,
		width,
		height,
		colors,
	};
	// iOS の版で大きさが違うので、実物に尋ねる。
	let switch = UISwitch::new(mtm).intrinsicContentSize();
	let stepper = UIStepper::new(mtm).intrinsicContentSize();

	vec![
		entry(
			ControlKind::Switch,
			switch.width as f32,
			switch.height as f32,
			&["tint", "track", "thumb"],
		),
		entry(
			ControlKind::Slider,
			0.0,
			height(&UISlider::new(mtm)).max(30.0),
			&["tint", "track", "thumb"],
		),
		entry(ControlKind::Progress, 0.0, 8.0, &["tint", "track"]),
		entry(ControlKind::Spinner, 0.0, 0.0, &["tint"]),
		entry(
			ControlKind::Segments,
			0.0,
			height(&UISegmentedControl::new(mtm)).max(28.0),
			&["tint"],
		),
		entry(
			ControlKind::Stepper,
			stepper.width as f32,
			stepper.height as f32,
			&[],
		),
		entry(ControlKind::Pages, 0.0, 26.0, &["tint", "track"]),
	]
}

/// 色を UIKit の色にする。
fn ui_color(color: Option<Color>) -> Option<Retained<UIColor>> {
	color.map(|color| {
		UIColor::initWithRed_green_blue_alpha(
			UIColor::alloc(),
			f64::from(color.r),
			f64::from(color.g),
			f64::from(color.b),
			f64::from(color.a),
		)
	})
}

impl SystemControl {
	/// 部品を作り、操作を `owner` に知らせるようにする。UIKit にない種類なら None。
	pub fn create(owner: &RootController, kind: ControlKind) -> Option<Self> {
		let mtm = owner.mtm();
		let widget = match kind {
			ControlKind::Switch => Widget::Switch(UISwitch::new(mtm)),
			ControlKind::Slider => Widget::Slider(UISlider::new(mtm)),
			ControlKind::Progress => Widget::Progress(UIProgressView::new(mtm)),
			ControlKind::Spinner => Widget::Spinner(UIActivityIndicatorView::new(mtm)),
			ControlKind::Segments => Widget::Segments(UISegmentedControl::new(mtm)),
			ControlKind::Stepper => Widget::Stepper(UIStepper::new(mtm)),
			ControlKind::Pages => Widget::Pages(UIPageControl::new(mtm)),
			ControlKind::Checkbox | ControlKind::Radio => return None,
		};
		let this = Self { widget, last: None };

		if let Some(control) = this.control() {
			let listen = |action, events| {
				// SAFETY: RootController は同じ形のメソッドを持つ。UIControl は相手を保持しないが、
				// 部品のビューは RootController のビューの中だけにあり、先に破棄される。
				unsafe { control.addTarget_action_forControlEvents(Some(owner), action, events) };
			};

			listen(sel!(ruvoControlChanged:), UIControlEvents::ValueChanged);

			if kind == ControlKind::Slider {
				listen(sel!(ruvoControlBegan:), UIControlEvents::TouchDown);
				listen(
					sel!(ruvoControlEnded:),
					UIControlEvents::TouchUpInside
						| UIControlEvents::TouchUpOutside
						| UIControlEvents::TouchCancel,
				);
			}
		}

		// SAFETY: UIView の公開されたプロパティで、真偽値だけを渡す。
		let _: () = unsafe { msg_send![this.view(), setAccessibilityElementsHidden: true] };

		Some(this)
	}

	/// 部品のビュー。
	pub fn view(&self) -> &UIView {
		match &self.widget {
			Widget::Switch(view) => view,
			Widget::Slider(view) => view,
			Widget::Progress(view) => view,
			Widget::Spinner(view) => view,
			Widget::Segments(view) => view,
			Widget::Stepper(view) => view,
			Widget::Pages(view) => view,
		}
	}

	/// 操作を受ける部品なら返す。
	fn control(&self) -> Option<&UIControl> {
		match &self.widget {
			Widget::Switch(view) => Some(view),
			Widget::Slider(view) => Some(view),
			Widget::Segments(view) => Some(view),
			Widget::Stepper(view) => Some(view),
			Widget::Pages(view) => Some(view),
			Widget::Progress(_) | Widget::Spinner(_) => None,
		}
	}

	/// 値と見た目を合わせる。前と同じでも、利用者が動かした後は値がずれているので確かめる。
	pub fn update(&mut self, control: &Control) {
		let animated = self.last.is_some();
		let recolor = self.last.as_ref().is_none_or(|last| {
			(last.tint, last.track, last.thumb) != (control.tint, control.track, control.thumb)
		});

		self.view().setAlpha(f64::from(control.opacity));

		if recolor {
			self.recolor(control);
		}

		let value = control.value.unwrap_or_default();
		let index = control.value.map_or(-1, |value| value as isize);

		match &self.widget {
			Widget::Switch(view) => {
				if view.isOn() != control.is_on() {
					view.setOn_animated(control.is_on(), animated);
				}
			}
			Widget::Slider(view) => {
				// 指で動かしている間は、刻みに丸めた値で引き戻さない。
				if !view.isTracking() && (view.value() - value).abs() > f32::EPSILON {
					view.setValue_animated(value, animated);
				}
			}
			Widget::Progress(view) => {
				if (view.progress() - value).abs() > f32::EPSILON {
					view.setProgress_animated(value, animated);
				}
			}
			Widget::Spinner(view) => {
				if !view.isAnimating() {
					view.startAnimating();
				}
			}
			Widget::Segments(view) => {
				if self.last.as_ref().is_none_or(|last| last.items != control.items) {
					view.removeAllSegments();

					for (at, label) in control.items.iter().enumerate() {
						view.insertSegmentWithTitle_atIndex_animated(
							Some(&NSString::from_str(label)),
							at,
							false,
						);
					}
				}

				if view.selectedSegmentIndex() != index {
					view.setSelectedSegmentIndex(index);
				}
			}
			Widget::Stepper(view) => {
				// 押した向きだけを知らせるため、部品の値はいつも 0 に戻す。
				view.setMinimumValue(if control.at_min { 0.0 } else { -1.0 });
				view.setMaximumValue(if control.at_max { 0.0 } else { 1.0 });
				view.setValue(0.0);
			}
			Widget::Pages(view) => {
				view.setNumberOfPages(control.items.len() as isize);

				if view.currentPage() != index {
					view.setCurrentPage(index);
				}
			}
		}

		self.last = Some(control.clone());
	}

	/// 色を合わせる。None は OS の標準に戻す。
	fn recolor(&self, control: &Control) {
		let tint = ui_color(control.tint);
		let track = ui_color(control.track);
		let thumb = ui_color(control.thumb);

		match &self.widget {
			Widget::Switch(view) => {
				view.setOnTintColor(tint.as_deref());
				view.setThumbTintColor(thumb.as_deref());
				// 切っているときの色を変える API はないので、同じ形の背景を後ろに見せる。
				view.setBackgroundColor(track.as_deref());
				view.layer()
					.setCornerRadius(view.intrinsicContentSize().height / 2.0);
			}
			Widget::Slider(view) => {
				view.setMinimumTrackTintColor(tint.as_deref());
				view.setMaximumTrackTintColor(track.as_deref());
				view.setThumbTintColor(thumb.as_deref());
			}
			Widget::Progress(view) => {
				view.setProgressTintColor(tint.as_deref());
				view.setTrackTintColor(track.as_deref());
			}
			// SAFETY: 色か、標準に戻す nil を受け取る公開されたプロパティ。
			Widget::Spinner(view) => unsafe { view.setColor(tint.as_deref()) },
			Widget::Segments(view) => view.setSelectedSegmentTintColor(tint.as_deref()),
			Widget::Pages(view) => {
				// 標準の点は白いので、明るい背景でも見える色にする。
				let current = tint.unwrap_or_else(UIColor::labelColor);
				let others = track.unwrap_or_else(UIColor::tertiaryLabelColor);

				view.setCurrentPageIndicatorTintColor(Some(&current));
				view.setPageIndicatorTintColor(Some(&others));
			}
			Widget::Stepper(_) => {}
		}
	}

	/// 切り抜きのビューの中の `frame` に置く。大きさの決まった部品は中央に置く。
	pub fn place(&self, frame: CGRect) {
		let view = self.view();
		let natural = view.intrinsicContentSize();
		let size = match &self.widget {
			Widget::Switch(_) | Widget::Stepper(_) => natural,
			Widget::Progress(_) => CGSize::new(frame.size.width, natural.height),
			Widget::Spinner(view) => {
				let side = frame.size.width.min(frame.size.height);
				let style = if side >= LARGE_SPINNER {
					UIActivityIndicatorViewStyle::Large
				} else {
					UIActivityIndicatorViewStyle::Medium
				};

				if view.activityIndicatorViewStyle() != style {
					view.setActivityIndicatorViewStyle(style);
					// 大きさを変えると標準の色に戻る。
					if let Some(last) = &self.last {
						self.recolor(last);
					}
				}

				let natural = view.intrinsicContentSize();
				let scale = side / natural.width.max(1.0);

				view.setTransform(CGAffineTransform {
					a: scale,
					b: 0.0,
					c: 0.0,
					d: scale,
					tx: 0.0,
					ty: 0.0,
				});
				natural
			}
			Widget::Slider(_) | Widget::Segments(_) | Widget::Pages(_) => frame.size,
		};

		view.setBounds(CGRect::new(CGPoint::ZERO, size));
		view.setCenter(CGPoint::new(
			frame.origin.x + frame.size.width / 2.0,
			frame.origin.y + frame.size.height / 2.0,
		));
	}

	/// 利用者が動かした後の値を、Engine に渡す形で返す。
	fn moved(&self) -> Option<f32> {
		Some(match &self.widget {
			Widget::Switch(view) => f32::from(u8::from(view.isOn())),
			Widget::Slider(view) => view.value(),
			Widget::Segments(view) => view.selectedSegmentIndex() as f32,
			Widget::Pages(view) => view.currentPage() as f32,
			Widget::Stepper(view) => {
				let by = view.value();

				view.setValue(0.0);
				by as f32
			}
			Widget::Progress(_) | Widget::Spinner(_) => return None,
		})
	}
}

/// 部品の操作で、Engine に知らせるもの。
#[derive(Clone, Copy)]
pub enum Moment {
	Began,
	Changed,
	Ended,
}

impl RootController {
	/// 動いた部品を探し、要素の番号と値を Engine に知らせる。
	pub(super) fn control_moved(&self, sender: &AnyObject, moment: Moment) {
		let found = self.ivars().overlays.borrow().find_control(sender);
		let Some((node, value)) = found else {
			return;
		};
		let event = match moment {
			Moment::Began => ControlEvent::Start,
			Moment::Ended => ControlEvent::End,
			Moment::Changed => match value {
				Some(value) => ControlEvent::Change(value),
				None => return,
			},
		};

		self.drive(|host| host.engine.control_event(node, event));
	}
}

impl SystemControl {
	/// 操作を知らせてきた相手がこの部品なら、番号と今の値を返す。
	pub fn matches(
		&self,
		node: NodeId,
		sender: &AnyObject,
		read: bool,
	) -> Option<(NodeId, Option<f32>)> {
		let view: &AnyObject = self.view();

		std::ptr::eq(view, sender).then(|| (node, read.then(|| self.moved()).flatten()))
	}
}

/// 一覧の中身が操作部品なら返す。
pub fn content(content: &OverlayContent) -> Option<&Control> {
	match content {
		OverlayContent::Control(control) => Some(control),
		_ => None,
	}
}
