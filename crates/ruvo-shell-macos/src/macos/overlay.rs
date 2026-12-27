//! 動画の再生と、OS とアプリの UI 部品を、描画面の上の要素の位置に重ねる。
//!
//! 要素ごとに、見える範囲で切り抜くビューを置き、その中に AVPlayerLayer か部品のビューを要素の枠で
//! 置く。動画のビューはマウスの操作を受けず、親の HostView に渡る。部品のビューは操作を受ける。

use std::collections::HashMap;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::NSView;
use objc2_foundation::{NSPoint, NSRect, NSSize};
use ruvo_platform::{ControlEvent, NodeId, Overlay, OverlayContent, Rect};

use super::control::SystemControl;
use super::platform::OverlayLayer;
use super::view::HostView;

/// 表示している中身。
enum Content {
	#[cfg(feature = "video")]
	Video {
		view: Retained<NSView>,
		layer: Retained<objc2_quartz_core::CALayer>,
	},
	#[cfg(feature = "native")]
	Native {
		/// 部品本体。破棄すると Swift 側も解放する。
		handle: ruvo_native_apple::ViewHandle,
		/// 最後に渡した値。同じなら渡し直さない。
		data: String,
		view: Option<Retained<NSView>>,
	},
	Control(Box<SystemControl>),
}

/// 表示している一組。
struct Shown {
	clip: Retained<NSView>,
	content: Content,
}

/// 要素ごとの表示。
#[derive(Default)]
pub struct OverlayViews {
	shown: HashMap<NodeId, Shown>,
}

impl OverlayViews {
	/// 操作を知らせてきた部品の要素と、その操作を返す。
	pub fn find_control(
		&self,
		sender: &AnyObject,
		mtm: MainThreadMarker,
	) -> Option<(NodeId, Vec<ControlEvent>)> {
		self.shown
			.iter()
			.find_map(|(node, shown)| match &shown.content {
				Content::Control(control) if control.is(sender) => {
					Some((*node, control.moved(mtm)))
				}
				_ => None,
			})
	}
}

/// 論理ピクセルの四角形を AppKit の四角形にする。
fn ns_rect(rect: Rect) -> NSRect {
	NSRect::new(
		NSPoint::new(f64::from(rect.x), f64::from(rect.y)),
		NSSize::new(f64::from(rect.width), f64::from(rect.height)),
	)
}

/// 中身を持たないビューを作る。
fn plain_view(mtm: MainThreadMarker) -> Retained<NSView> {
	NSView::initWithFrame(NSView::alloc(mtm), NSRect::ZERO)
}

/// 切り抜くだけのビューを作る。
fn clip_view(mtm: MainThreadMarker) -> Retained<NSView> {
	let clip = plain_view(mtm);

	clip.setWantsLayer(true);

	if let Some(layer) = clip.layer() {
		layer.setMasksToBounds(true);
	}

	clip
}

impl HostView {
	/// 一覧に合わせて表示を作り、動かし、外す。Engine の処理が終わってから呼ぶ。
	pub(super) fn apply_overlays(&self, list: super::platform::OverlayList) {
		let mut views = self.ivars().overlays.borrow_mut();
		let mut next = HashMap::new();

		for (overlay, layer) in list {
			let old = views.shown.remove(&overlay.node);
			let Some(mut shown) = old.or_else(|| create(self, &overlay, &layer)) else {
				continue;
			};

			if unsafe { shown.clip.superview() }.is_none() {
				self.addSubview(&shown.clip);
			}

			update(&mut shown, &overlay, &layer);
			place(&shown, &overlay);
			next.insert(overlay.node, shown);
		}

		for (_, shown) in views.shown.drain() {
			remove(shown);
		}

		views.shown = next;
	}
}

/// 新しい表示を作る。部品を組み込んでいなければ None。
fn create(owner: &HostView, overlay: &Overlay, layer: &OverlayLayer) -> Option<Shown> {
	let mtm = owner.mtm();

	match &overlay.content {
		// ガラスを表示できると答えないので、届かない。
		OverlayContent::Glass { .. } => None,
		OverlayContent::Video { .. } => {
			#[cfg(feature = "video")]
			{
				let layer = layer.clone()?;
				let clip = clip_view(mtm);

				let view = plain_view(mtm);

				// レイヤーを先に渡すと、ビューは中身を描かずにレイヤーを見せるだけになる。
				view.setLayer(Some(&layer));
				view.setWantsLayer(true);
				clip.addSubview(&view);
				Some(Shown {
					clip,
					content: Content::Video { view, layer },
				})
			}
			#[cfg(not(feature = "video"))]
			{
				let _ = layer;
				None
			}
		}
		OverlayContent::Native { module, .. } => {
			#[cfg(feature = "native")]
			{
				Some(Shown {
					clip: clip_view(mtm),
					content: Content::Native {
						handle: ruvo_native_apple::ViewHandle::create(module)?,
						data: String::new(),
						view: None,
					},
				})
			}
			#[cfg(not(feature = "native"))]
			{
				let _ = module;
				None
			}
		}
		OverlayContent::Control(control) => {
			let view = SystemControl::create(owner, control.kind)?;
			let clip = clip_view(mtm);

			clip.addSubview(view.view());
			Some(Shown {
				clip,
				content: Content::Control(Box::new(view)),
			})
		}
	}
}

/// 中身の変化を反映する。
fn update(shown: &mut Shown, overlay: &Overlay, layer: &OverlayLayer) {
	match &mut shown.content {
		#[cfg(feature = "video")]
		Content::Video {
			view,
			layer: current,
		} => {
			if let Some(layer) = layer
				&& (current != layer || view.layer().as_ref() != Some(layer))
			{
				view.setLayer(Some(layer));
				view.setWantsLayer(true);
				*current = layer.clone();
			}
		}
		#[cfg(feature = "native")]
		Content::Native { handle, data, view } => {
			let _ = layer;
			let OverlayContent::Native { data: latest, .. } = &overlay.content else {
				return;
			};

			if data == latest {
				return;
			}

			data.clone_from(latest);

			let Some(pointer) = handle.update(latest) else {
				return;
			};
			// SAFETY: Swift は部品が持ち続ける NSView を返す。ここで参照を一つ増やして保持する。
			let next = unsafe { Retained::retain(pointer.cast::<NSView>()) };

			if let Some(next) = next
				&& view.as_ref() != Some(&next)
			{
				if let Some(old) = view.take() {
					old.removeFromSuperview();
				}

				shown.clip.addSubview(&next);
				*view = Some(next);
			}
		}
		Content::Control(view) => {
			let _ = layer;

			if let OverlayContent::Control(control) = &overlay.content {
				view.update(control);
			}
		}
	}
}

/// 画面から外す。
fn remove(shown: Shown) {
	shown.clip.removeFromSuperview();
}

/// 切り抜きのビューを見える範囲に、中身を要素の枠に置く。
fn place(shown: &Shown, overlay: &Overlay) {
	let clip = overlay.clip;
	let frame = overlay.frame;
	// 切り抜きのビューは反転していないので、下からの位置で置く。
	let inside = Rect::new(
		frame.x - clip.x,
		clip.height - (frame.y - clip.y) - frame.height,
		frame.width,
		frame.height,
	);

	shown.clip.setHidden(!overlay.visible);
	shown.clip.setFrame(ns_rect(clip));

	match &shown.content {
		#[cfg(feature = "video")]
		Content::Video { view, .. } => view.setFrame(ns_rect(inside)),
		#[cfg(feature = "native")]
		Content::Native { view, .. } => {
			if let Some(view) = view {
				view.setFrame(ns_rect(inside));
			}
		}
		Content::Control(view) => view.place(ns_rect(inside)),
	}
}
