//! 点の下にある要素と、スクロールできる範囲を調べる。

use velix_platform::{NodeId, Point, Rect, Viewport};

use crate::css::style::{Display, Overflow};
use crate::paint::stacking::{Layer, Stacking, is_fixed_to_screen};
use crate::paint::{fixed_origin, stretch};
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
	let search = Search {
		tree,
		stacking: Stacking::new(tree),
		screen: point,
	};

	search.node(tree.root?, point)
}

/// 点の下を、描く順の逆に調べる。
struct Search<'a> {
	tree: &'a Tree,
	stacking: Stacking<'a>,
	/// 画面の左上からの位置。
	screen: Point,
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

impl Search<'_> {
	/// 要素と子孫から探す。`point` は、変形する前の枠の左上からの位置。
	fn node(&self, id: NodeId, point: Point) -> Option<Hit> {
		let node = &self.tree.nodes[&id];
		let style = &node.style;
		let rect = node.layout.rect;

		if style.layout.display == Display::None {
			return None;
		}

		let point = match !style.paint.has_transform() {
			true => point,
			false => {
				let matrix = style.paint.transform_matrix(rect.width, rect.height);

				matrix.invert()?.apply(point)
			}
		};
		let layers = match self.stacking.is_context(id) {
			true => self.stacking.layers(id),
			false => Vec::new(),
		};
		let (behind, front) = layers.split_at(layers.partition_point(|layer| layer.z < 0));
		let find = |layers: &[Layer]| {
			(layers.iter().rev()).find_map(|layer| self.layer(node, point, layer))
		};

		find(front)
			.or_else(|| self.content(id, node, point))
			.or_else(|| find(behind))
			.or_else(|| {
				let accepts = !style.text.no_pointer && !style.text.hidden;

				(accepts && is_inside(node, point)).then_some(Hit { id, text: None })
			})
	}

	/// 普通の並びの子と、自分の文字から探す。
	fn content(&self, id: NodeId, node: &Node, point: Point) -> Option<Hit> {
		let inner = enter(node, point)?;
		let child = (self.stacking.in_flow(id).into_iter().rev()).find_map(|child| {
			let at = self.tree.nodes[&child].layout.rect;

			self.node(child, shift(inner, at.x, at.y))
		});

		if child.is_some() {
			return child;
		}

		// 配置し直す前は、消えた要素が段落に残っていることがある。
		let accepts = |id: &NodeId| {
			let text = self.tree.get(*id).map(|node| &node.style.text);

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

		text.filter(|hit| accepts(&hit.id))
	}

	/// 重ね合わせの範囲の段から探す。`point` は、範囲を作る要素 `base` の左上からの位置。
	fn layer(&self, base: &Node, point: Point, layer: &Layer) -> Option<Hit> {
		if layer.fixed {
			let at = fixed_origin(self.tree, layer.id);

			return self.node(layer.id, shift(self.screen, at.x, at.y));
		}

		let mut point = enter(base, point)?;

		for id in &layer.between {
			let node = &self.tree.nodes[id];
			let at = node.layout.rect;

			point = enter(node, shift(point, at.x, at.y))?;
		}

		let at = self.tree.nodes[&layer.id].layout.rect;

		self.node(layer.id, shift(point, at.x, at.y))
	}
}

/// 要素の左上からの位置が、枠の中かを返す。
fn is_inside(node: &Node, point: Point) -> bool {
	let rect = node.layout.rect;

	Rect::new(0.0, 0.0, rect.width, rect.height).contains(point)
}

/// 要素の左上からの位置を、中身の座標での位置にする。切り抜きの外なら `None`。
fn enter(node: &Node, point: Point) -> Option<Point> {
	if node.style.clips() && !is_inside(node, point) {
		return None;
	}

	let scroll = node.layout.offset();

	Some(shift(unstretch(node, point)?, -scroll.x, -scroll.y))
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

/// 画面上の点を、要素の左上からの位置にする。[`Search::node`] と同じ順に変形とスクロールを戻す。
/// 変形が逆にたどれないときは `None`。
pub fn local_point(tree: &Tree, id: NodeId, point: Point) -> Option<Point> {
	let mut chain = Vec::new();

	for id in tree.path(id) {
		chain.push(id);

		// 固定した要素より上の、位置と変形は影響しない。
		if is_fixed_to_screen(tree, id) {
			break;
		}
	}

	let top = *chain.last()?;
	let mut point = match is_fixed_to_screen(tree, top) {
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

		if node.style.paint.has_transform() {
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

		if is_fixed_to_screen(tree, id) {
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
