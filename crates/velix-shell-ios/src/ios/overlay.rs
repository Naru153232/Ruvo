//! 動画の再生とアプリの UI 部品を、描画面の上の要素の位置に重ねる。
//!
//! 要素ごとに、見える範囲で切り抜くビューを置き、その中に AVPlayerLayer か部品のビューを要素の枠で
//! 置く。動画のビューは触れても入力を受けず、下の描画面に渡す。部品のビューは操作を受ける。

use std::collections::HashMap;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_ui_kit::UIView;
use velix_platform::{NodeId, Overlay, OverlayContent, Rect};

use super::controller::RootController;
use super::platform::OverlayLayer;

/// 表示している中身。
enum Content {
	#[cfg(feature = "video")]
	Video(Retained<objc2_quartz_core::CALayer>),
	#[cfg(feature = "native")]
	Native {
		/// 部品本体。破棄すると Swift 側も解放する。
		handle: velix_native_apple::ViewHandle,
		/// 最後に渡した値。同じなら渡し直さない。
		data: String,
		view: Option<Retained<UIView>>,
	},
}

/// 表示している一組。
struct Shown {
	clip: Retained<UIView>,
	content: Content,
}

/// 要素ごとの表示。
#[derive(Default)]
pub struct OverlayViews {
	shown: HashMap<NodeId, Shown>,
}

/// 論理ピクセルの四角形を UIKit の四角形にする。
fn cg_rect(rect: Rect) -> CGRect {
	CGRect::new(
		CGPoint::new(f64::from(rect.x), f64::from(rect.y)),
		CGSize::new(f64::from(rect.width), f64::from(rect.height)),
	)
}

/// 切り抜くだけのビューを作る。`interactive` は、中の部品が操作を受けるか。
fn clip_view(mtm: MainThreadMarker, interactive: bool) -> Retained<UIView> {
	let view = UIView::initWithFrame(UIView::alloc(mtm), CGRect::ZERO);

	view.setClipsToBounds(true);
	view.setUserInteractionEnabled(interactive);
	view
}

impl RootController {
	/// 一覧に合わせて表示を作り、動かし、外す。Engine の処理が終わってから呼ぶ。
	pub(super) fn apply_overlays(&self, list: super::platform::OverlayList) {
		let mtm = self.mtm();
		let parent = self.text_view();
		let mut views = self.ivars().overlays.borrow_mut();
		let mut next = HashMap::new();

		for (overlay, layer) in list {
			let old = views.shown.remove(&overlay.node);
			let Some(mut shown) = old.or_else(|| create(mtm, &overlay, &layer)) else {
				continue;
			};

			if shown.clip.superview().is_none() {
				parent.addSubview(&shown.clip);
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
fn create(mtm: MainThreadMarker, overlay: &Overlay, layer: &OverlayLayer) -> Option<Shown> {
	match &overlay.content {
		OverlayContent::Video { .. } => {
			#[cfg(feature = "video")]
			{
				let layer = layer.clone()?;
				let clip = clip_view(mtm, false);

				clip.layer().addSublayer(&layer);
				Some(Shown {
					clip,
					content: Content::Video(layer),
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
					clip: clip_view(mtm, true),
					content: Content::Native {
						handle: velix_native_apple::ViewHandle::create(module)?,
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
	}
}

/// 中身の変化を反映する。
fn update(shown: &mut Shown, overlay: &Overlay, layer: &OverlayLayer) {
	match &mut shown.content {
		#[cfg(feature = "video")]
		Content::Video(current) => {
			if let Some(layer) = layer
				&& (current != layer || layer.superlayer().is_none())
			{
				current.removeFromSuperlayer();
				shown.clip.layer().addSublayer(layer);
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
			// SAFETY: Swift は部品が持ち続ける UIView を返す。ここで参照を一つ増やして保持する。
			let next = unsafe { Retained::retain(pointer.cast::<UIView>()) };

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
	}
}

/// 画面から外す。
fn remove(shown: Shown) {
	#[cfg(feature = "video")]
	if let Content::Video(layer) = &shown.content {
		layer.removeFromSuperlayer();
	}

	shown.clip.removeFromSuperview();
}

/// 切り抜きのビューを見える範囲に、中身を要素の枠に置く。
fn place(shown: &Shown, overlay: &Overlay) {
	let clip = overlay.clip;
	let frame = overlay.frame;
	let inside = Rect::new(
		frame.x - clip.x,
		frame.y - clip.y,
		frame.width,
		frame.height,
	);

	shown.clip.setHidden(!overlay.visible);
	shown.clip.setFrame(cg_rect(clip));

	match &shown.content {
		#[cfg(feature = "video")]
		Content::Video(layer) => {
			// 位置を変えるたびに動きが付かないよう、暗黙のアニメーションを止める。
			objc2_quartz_core::CATransaction::begin();
			objc2_quartz_core::CATransaction::setDisableActions(true);
			layer.setFrame(cg_rect(inside));
			objc2_quartz_core::CATransaction::commit();
		}
		#[cfg(feature = "native")]
		Content::Native { view, .. } => {
			if let Some(view) = view {
				view.setFrame(cg_rect(inside));
			}
		}
	}
}
