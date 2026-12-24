//! 動画の再生を、描画面の上の要素の位置に重ねる。
//!
//! 要素ごとに、見える範囲で切り抜くビューを置き、その中に AVPlayerLayer を要素の枠で置く。
//! ビューは触れても入力を受けず、下の描画面に渡す。

use std::collections::HashMap;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_quartz_core::CALayer;
use objc2_ui_kit::UIView;
use velix_platform::{NodeId, Overlay, Rect};

use super::controller::RootController;

/// 表示している一組。
struct Shown {
	clip: Retained<UIView>,
	layer: Retained<CALayer>,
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

/// 入力を受けない、切り抜くだけのビューを作る。
fn clip_view(mtm: MainThreadMarker) -> Retained<UIView> {
	let view = UIView::initWithFrame(UIView::alloc(mtm), CGRect::ZERO);

	view.setClipsToBounds(true);
	view.setUserInteractionEnabled(false);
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
			let mut shown = views.shown.remove(&overlay.node).unwrap_or_else(|| {
				let clip = clip_view(mtm);

				parent.addSubview(&clip);
				Shown {
					clip,
					layer: layer.clone(),
				}
			});

			if shown.layer != layer || layer.superlayer().is_none() {
				shown.layer.removeFromSuperlayer();
				shown.clip.layer().addSublayer(&layer);
				shown.layer = layer;
			}

			place(&shown, &overlay);
			next.insert(overlay.node, shown);
		}

		for (_, shown) in views.shown.drain() {
			shown.layer.removeFromSuperlayer();
			shown.clip.removeFromSuperview();
		}

		views.shown = next;
	}
}

/// 切り抜きのビューを見える範囲に、レイヤーを要素の枠に置く。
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
	// 位置を変えるたびに動きが付かないよう、暗黙のアニメーションを止める。
	objc2_quartz_core::CATransaction::begin();
	objc2_quartz_core::CATransaction::setDisableActions(true);
	shown.layer.setFrame(cg_rect(inside));
	objc2_quartz_core::CATransaction::commit();
}
