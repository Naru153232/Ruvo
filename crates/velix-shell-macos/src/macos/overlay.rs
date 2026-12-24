//! 動画の再生を、描画面の上の要素の位置に重ねる。
//!
//! 要素ごとに、見える範囲で切り抜くビューと、AVPlayerLayer を持つビューを一組置く。このビューは
//! 上下が反転しているので、切り抜きのビューは左上を原点に置ける。中のビューは普通の向きで置く。
//! マウスの操作はビューが受けず、親の HostView に渡る。

use std::collections::HashMap;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::NSView;
use objc2_foundation::{NSPoint, NSRect, NSSize};
use objc2_quartz_core::CALayer;
use velix_platform::{NodeId, Overlay, Rect};

use super::view::HostView;

/// 表示している一組。
struct Shown {
	clip: Retained<NSView>,
	video: Retained<NSView>,
	layer: Retained<CALayer>,
}

/// 要素ごとの表示。
#[derive(Default)]
pub struct OverlayViews {
	shown: HashMap<NodeId, Shown>,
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

impl HostView {
	/// 一覧に合わせて表示を作り、動かし、外す。Engine の処理が終わってから呼ぶ。
	pub(super) fn apply_overlays(&self, list: super::platform::OverlayList) {
		let mtm = self.mtm();
		let mut views = self.ivars().overlays.borrow_mut();
		let mut next = HashMap::new();

		for (overlay, layer) in list {
			let mut shown = views.shown.remove(&overlay.node).unwrap_or_else(|| {
				let clip = plain_view(mtm);
				let video = plain_view(mtm);

				clip.setWantsLayer(true);

				if let Some(layer) = clip.layer() {
					layer.setMasksToBounds(true);
				}

				clip.addSubview(&video);
				self.addSubview(&clip);
				Shown {
					clip,
					video,
					layer: layer.clone(),
				}
			});

			if shown.layer != layer || shown.video.layer().as_ref() != Some(&layer) {
				// レイヤーを先に渡すと、ビューは中身を描かずにレイヤーを見せるだけになる。
				shown.video.setLayer(Some(&layer));
				shown.video.setWantsLayer(true);
				shown.layer = layer;
			}

			place(&shown, &overlay);
			next.insert(overlay.node, shown);
		}

		for (_, shown) in views.shown.drain() {
			shown.clip.removeFromSuperview();
		}

		views.shown = next;
	}
}

/// 切り抜きのビューを見える範囲に、中のビューを要素の枠に置く。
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
	shown.video.setFrame(ns_rect(inside));
}
