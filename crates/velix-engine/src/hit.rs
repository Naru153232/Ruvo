//! 点の下にある要素と、スクロールできる範囲を調べる。

use velix_platform::{NodeId, Point, Rect, Viewport};

use crate::css::style::{Display, Overflow, Position};
use crate::paint::{fixed_nodes, fixed_origin, paint_order, stretch};
use crate::selection::TextPoint;
use crate::text::Run;
use crate::tree::{Node, Tree};

/// 点の下にあるもの。
pub struct Hit {
	pub id: NodeId,
	/// 文字の上なら、最も近い文字の境界。
	pub text: Option<TextPoint>,
}

/// 一番手前にある要素を返す。`point` は画面の左上からの位置。
pub fn hit(tree: &Tree, point: Point) -> Option<NodeId> {
	hit_front(tree, point).map(|hit| hit.id)
}

/// 一番手前にある文字の位置を返す。文字の上でなければ `None`。
pub fn hit_text(tree: &Tree, point: Point) -> Option<TextPoint> {
	hit_front(tree, point)?.text
}

/// 一番手前にある要素と、その文字の位置を返す。
pub fn hit_front(tree: &Tree, point: Point) -> Option<Hit> {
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

/// 端より先へ引いて伸ばした中身の上の点を、伸ばす前の位置に戻す。
fn unstretch(node: &Node, point: Point) -> Option<Point> {
	let rect = node.layout.rect;

	match stretch(node, Rect::new(0.0, 0.0, rect.width, rect.height)) {
		Some(matrix) => Some(matrix.invert()?.apply(point)),
		None => Some(point),
	}
}

/// 要素と子孫から探す。`point` は、変形する前の枠の左上からの位置。
fn hit_node(tree: &Tree, id: NodeId, point: Point) -> Option<Hit> {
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
	let inner = shift(unstretch(node, point)?, -scroll.x, -scroll.y);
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
	let mut runs = node.layout.runs.iter().enumerate();
	let text = runs.find_map(|(index, run)| {
		let (source, offset) = hit_run(run, inner)?;
		let point = TextPoint {
			run: (id, index),
			offset,
		};

		Some(Hit {
			id: source,
			text: Some(point),
		})
	});
	let own = || (inside && accepts(&id)).then_some(Hit { id, text: None });

	text.filter(|hit| accepts(&hit.id)).or_else(own)
}

/// 段落の中の、点の下にある文字列の要素と、文字の位置を返す。
fn hit_run(run: &Run, point: Point) -> Option<(NodeId, usize)> {
	if !run.rect.contains(point) {
		return None;
	}

	let layout = run.shown.as_ref()?;
	let offset = layout.offset_at(shift(point, run.rect.x, run.rect.y));

	run.source_at(offset).map(|source| (source, offset))
}

/// 画面上の点を、要素の左上からの位置にする。`hit_node` と同じ順に変形とスクロールを戻す。
/// 変形が逆にたどれないときは `None`。
pub fn local_point(tree: &Tree, id: NodeId, point: Point) -> Option<Point> {
	let mut chain = Vec::new();

	for id in tree.path(id) {
		chain.push(id);

		// 固定した要素より上の、位置と変形は影響しない。
		if tree.nodes[&id].style.layout.position == Position::Fixed {
			break;
		}
	}

	let top = *chain.last()?;
	let mut point = match tree.nodes[&top].style.layout.position == Position::Fixed {
		true => {
			let at = fixed_origin(tree, top);

			shift(point, at.x, at.y)
		}
		false => point,
	};
	let mut ancestors = chain.into_iter().rev().peekable();

	while let Some(id) = ancestors.next() {
		let node = &tree.nodes[&id];
		let rect = node.layout.rect;

		if !node.style.paint.transform.is_empty() {
			let matrix = node.style.paint.transform_matrix(rect.width, rect.height);

			point = matrix.invert()?.apply(point);
		}

		if let Some(child) = ancestors.peek() {
			let scroll = node.layout.offset();
			let at = tree.nodes[child].layout.rect;

			point = unstretch(node, point)?;
			point = shift(point, at.x - scroll.x, at.y - scroll.y);
		}
	}

	Some(point)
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
