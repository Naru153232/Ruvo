//! 一部の要素を OS の表示やスクロール用に別の面に描く。

use ruvo_platform::{Color, Command, NodeId, Point, Rect, Scene, Size, Transform};

use super::{Frame, Painter};
use crate::scroll::NativePage;

/// `id` の要素とその中身だけを、要素の左上を原点にして描く。OS の表示に渡す画像に使う。
pub fn paint_subtree(mut painter: Painter<'_>, id: NodeId) -> Option<Scene> {
	let rect = painter.tree.get(id)?.layout.rect;

	if rect.width <= 0.0 || rect.height <= 0.0 {
		return None;
	}

	painter.bounds = Rect::new(0.0, 0.0, rect.width, rect.height);
	painter.node(id, Point::default(), None);
	Some(finish(painter, Color::TRANSPARENT))
}

/// 通常の画面上の位置で描き、余白を含む範囲を別面の左上へ移す。
///
/// 先にスクロール位置から余白を引くと、倍率によっては端数が失われ、半画素の境界が変わる。
pub fn paint_page(mut painter: Painter<'_>, page: NativePage, margin: f32) -> Option<Scene> {
	let root = page.id;
	let rect = page.rect;
	let at = Point {
		x: rect.x,
		y: rect.y,
	};
	let bounds = Rect::new(
		rect.x,
		rect.y - margin,
		rect.width,
		rect.height + 2.0 * margin,
	);
	let shift = Transform::translate(-bounds.x, -bounds.y);

	painter.tree.get(root)?;
	painter.stacking.force_context(root);
	painter.bounds = bounds;
	painter.commands.push(Command::PushTransform(shift));
	painter.node(
		root,
		at,
		Some(Frame {
			root,
			at,
			rect: bounds,
		}),
	);
	painter.commands.push(Command::PopTransform);
	Some(finish(painter, page.background))
}

/// 上下の命令を1枚にまとめ、描いた範囲の大きさを返す。
fn finish(painter: Painter<'_>, background: Color) -> Scene {
	let (mut commands, top) = painter.layers.finish(painter.commands);

	commands.extend(top);
	Scene {
		size: Size {
			width: painter.bounds.width,
			height: painter.bounds.height,
		},
		scale: painter.viewport.scale,
		background,
		commands,
	}
}
