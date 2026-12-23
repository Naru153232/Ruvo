//! 点の下にある要素と、スクロールできる範囲を調べる。

use velix_platform::{NodeId, Point, Rect, Viewport};

use crate::css::style::{Display, Overflow, Position};
use crate::paint::{fixed_nodes, fixed_origin, paint_order};
use crate::text::Run;
use crate::tree::Tree;

/// 一番手前にある要素を返す。`point` は画面の左上からの位置。
pub fn hit(tree: &Tree, point: Point) -> Option<NodeId> {
	let fixed = fixed_nodes(tree);
	let front = fixed.iter().rev().find_map(|id| {
		let at = fixed_origin(tree, *id);

		hit_node(tree, *id, shift(point, at.x, at.y))
	});

	front.or_else(|| hit_node(tree, tree.root?, point))
}

/// 原点をずらす。
fn shift(point: Point, x: f32, y: f32) -> Point {
	Point {
		x: point.x - x,
		y: point.y - y,
	}
}

/// 要素と子孫から探す。`point` は、変形する前の枠の左上からの位置。
fn hit_node(tree: &Tree, id: NodeId, point: Point) -> Option<NodeId> {
	let node = &tree.nodes[&id];
	let style = &node.style;
	let rect = node.layout.rect;

	if style.layout.display == Display::None {
		return None;
	}

	let point = match style.paint.transform.is_empty() {
		true => point,
		false => {
			let matrix = style.paint.transform_matrix(rect.width, rect.height);

			matrix.invert()?.apply(point)
		}
	};
	let inside = Rect::new(0.0, 0.0, rect.width, rect.height).contains(point);

	if style.clips() && !inside {
		return None;
	}

	let scroll = node.layout.offset();
	let inner = shift(point, -scroll.x, -scroll.y);
	let child = paint_order(tree, id).into_iter().rev().find_map(|child| {
		let at = tree.nodes[&child].layout.rect;

		hit_node(tree, child, shift(inner, at.x, at.y))
	});

	if child.is_some() {
		return child;
	}

	// 配置し直す前は、消えた要素が段落に残っていることがある。
	let accepts = |id: &NodeId| {
		let text = tree.get(*id).map(|node| &node.style.text);

		text.is_some_and(|text| !text.no_pointer && !text.hidden)
	};
	let mut runs = node.layout.runs.iter();
	let text = runs.find_map(|run| hit_run(run, inner)).filter(accepts);

	text.or_else(|| Some(id).filter(|id| inside && accepts(id)))
}

/// 段落の中の、点の下にある文字列の要素を返す。
fn hit_run(run: &Run, point: Point) -> Option<NodeId> {
	if !run.rect.contains(point) {
		return None;
	}

	let layout = run.shown.as_ref()?;

	run.source_at(layout.offset_at(shift(point, run.rect.x, run.rect.y)))
}

/// 画面の左上から見た、枠の左上の位置を返す。変形は考えない。
pub fn screen_rect(tree: &Tree, id: NodeId) -> Rect {
	let size = tree.nodes[&id].layout.rect;
	let mut rect = Rect::new(0.0, 0.0, size.width, size.height);

	for id in tree.path(id) {
		let node = &tree.nodes[&id];

		if node.style.layout.position == Position::Fixed {
			// 固定した要素は、祖先がスクロールしても動かない。
			let at = fixed_origin(tree, id);

			return rect.offset(at.x, at.y);
		}

		let scroll = match node.parent.and_then(|parent| tree.get(parent)) {
			Some(parent) => parent.layout.offset(),
			None => Point::default(),
		};
		let at = node.layout.rect;

		rect = rect.offset(at.x - scroll.x, at.y - scroll.y);
	}

	rect
}

/// スクロールできる最大の量を返す。
pub fn scroll_range(tree: &Tree, id: NodeId, viewport: &Viewport) -> Point {
	let node = &tree.nodes[&id];
	let (style, layout) = (&node.style.layout, &node.layout);
	// 根は、キーボードに隠れた部分まで動かせるようにする。
	// 下端の枠(SafeAreaView)がすでに避けた分は、重ねて数えない。
	let hidden = match node.parent {
		None => (viewport.keyboard_height - style.border[2]).max(0.0),
		Some(_) => 0.0,
	};
	let room = |overflow, extent: f32, size: f32| match overflow {
		Overflow::Visible => 0.0,
		_ => (extent - size).max(0.0),
	};
	let width = layout.rect.width - style.border[1];
	let height = layout.rect.height - style.border[2] - hidden;

	Point {
		x: room(style.overflow_x, layout.extent.width, width),
		y: room(style.overflow_y, layout.extent.height, height),
	}
}
