//! `position: sticky` の位置。配置した位置を覚えておき、スクロールに合わせて枠をずらす。
//! 枠そのものを動かすので、描画と当たり判定は同じ位置を使う。

use velix_platform::{NodeId, Point};

use crate::css::style::{Overflow, Position};
use crate::tree::Tree;

/// ずらす前の位置と、ずらした後の位置。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stuck {
	base: Point,
	applied: Point,
}

/// すべての要素の位置を、今のスクロールに合わせる。
pub fn apply(tree: &mut Tree) {
	let Some(root) = tree.root else {
		return;
	};

	visit(tree, root, root, Point::default());
}

/// `id` と子孫を調べる。`origin` は、スクロールする祖先 `scroller` から見た親の位置。
fn visit(tree: &mut Tree, id: NodeId, scroller: NodeId, origin: Point) {
	restore(tree, id);

	let Some(node) = tree.nodes.get(&id) else {
		return;
	};

	if node.style.layout.position == Position::Sticky {
		stick(tree, id, scroller, origin);
	}

	let node = &tree.nodes[&id];
	let layout = &node.style.layout;
	let scrolls = layout.overflow_x != Overflow::Visible || layout.overflow_y != Overflow::Visible;
	let rect = node.layout.rect;
	let (scroller, origin) = match scrolls || id == scroller {
		true => (id, Point::default()),
		false => (
			scroller,
			Point {
				x: origin.x + rect.x,
				y: origin.y + rect.y,
			},
		),
	};
	let children = node.children.clone();

	for child in children {
		visit(tree, child, scroller, origin);
	}
}

/// ずらした位置を元に戻す。配置し直されていれば、新しい位置をそのまま使う。
fn restore(tree: &mut Tree, id: NodeId) {
	let Some(node) = tree.nodes.get_mut(&id) else {
		return;
	};
	let Some(stuck) = node.layout.stuck.take() else {
		return;
	};
	let rect = &mut node.layout.rect;

	if (rect.x, rect.y) == (stuck.applied.x, stuck.applied.y) {
		(rect.x, rect.y) = (stuck.base.x, stuck.base.y);
	}
}

/// 指定した端からはみ出さないように、親の枠の中でずらす。
fn stick(tree: &mut Tree, id: NodeId, scroller: NodeId, origin: Point) {
	let node = &tree.nodes[&id];
	let Some(parent) = node.parent else {
		return;
	};
	let (rect, inset) = (node.layout.rect, node.style.layout.inset);
	let view = &tree.nodes[&scroller];
	let (view_rect, scroll) = (view.layout.rect, view.layout.scroll);
	let border = view.style.layout.border;
	let container = &tree.nodes[&parent];
	let padding = container.layout.padding;
	let edge = container.style.layout.border;
	let size = match parent == scroller {
		true => container.layout.extent,
		false => velix_platform::Size {
			width: container.layout.rect.width,
			height: container.layout.rect.height,
		},
	};

	// `start` は左か上の指定、`end` は右か下の指定。
	let shift = |start: usize, end: usize, position: f32, length: f32, frame: [f32; 3]| {
		let [scrolled, view_length, view_border] = frame;
		let near = inset[start].map(|value| value.resolve(view_length));
		let far = inset[end].map(|value| value.resolve(view_length));
		let mut delta: f32 = 0.0;

		if let Some(far) = far {
			let limit = scrolled + view_length - view_border - far;

			delta = delta.min(limit - (position + length));
		}

		if let Some(near) = near {
			let limit = scrolled + border[start] + near;

			delta = delta.max(limit - position);
		}

		delta
	};
	// 親の中身の範囲より外へは動かさない。
	let within = |delta: f32, start: usize, end: usize, at: f32, length: f32, outer: f32| {
		let low = (padding[start] + edge[start] - at).min(0.0);
		let high = (outer - padding[end] - edge[end] - (at + length)).max(0.0);

		delta.clamp(low, high)
	};
	let x = shift(
		3,
		1,
		origin.x + rect.x,
		rect.width,
		[scroll.x, view_rect.width, border[1]],
	);
	let y = shift(
		0,
		2,
		origin.y + rect.y,
		rect.height,
		[scroll.y, view_rect.height, border[2]],
	);
	let applied = Point {
		x: rect.x + within(x, 3, 1, rect.x, rect.width, size.width),
		y: rect.y + within(y, 0, 2, rect.y, rect.height, size.height),
	};
	let layout = &mut tree.nodes.get_mut(&id).expect("調べた要素").layout;

	layout.stuck = Some(Stuck {
		base: Point {
			x: rect.x,
			y: rect.y,
		},
		applied,
	});
	(layout.rect.x, layout.rect.y) = (applied.x, applied.y);
}
