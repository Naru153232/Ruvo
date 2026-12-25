//! CSSの重ね合わせの範囲と、その中で描く順番。
//!
//! 重ね合わせの範囲を作る要素は、中身をまとめて1つの段に置く。位置を指定した子孫と、範囲を作る
//! 子孫は、間にある普通の要素を飛び越えて、最も近い範囲の段になる。
//! 描画と当たり判定は同じ順番を使う。

use std::collections::HashMap;

use velix_platform::NodeId;

use crate::css::style::{Display, Position, Style};
use crate::tree::{Node, Tree};

/// 範囲の中で、普通の並びとは別に描く要素。
#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
	pub id: NodeId,
	pub z: i32,
	/// 範囲を作る要素と、この要素の間にある要素。外側から並べ、両端は含まない。
	pub between: Vec<NodeId>,
	/// 画面に固定するか。間の要素のスクロールと切り抜きは影響しない。
	pub fixed: bool,
}

/// 画面全体の重ね方。
pub struct Stacking<'a> {
	tree: &'a Tree,
	/// 画面に固定した要素。キーは、描く範囲の中で代わりに位置を決める要素。
	fixed: HashMap<NodeId, Vec<NodeId>>,
	/// すべての要素より手前に出す要素。奥から並べる。
	top: Vec<Layer>,
}

/// 中身をまとめて重ねる要素かを返す。
fn is_context(tree: &Tree, node: &Node) -> bool {
	let (layout, paint) = (&node.style.layout, &node.style.paint);

	node.parent.is_none()
		|| matches!(layout.position, Position::Fixed | Position::Sticky)
		|| paint.opacity < 1.0
		|| paint.holds_fixed()
		|| z_index(tree, node).is_some()
}

/// 効果のある `z-index` を返す。位置を指定した要素と、flex と grid の子にだけ効く。
fn z_index(tree: &Tree, node: &Node) -> Option<i32> {
	let positioned = node.style.layout.position != Position::Static;
	let parent = node.parent.and_then(|parent| tree.get(parent));
	let is_item = parent
		.is_some_and(|parent| matches!(parent.style.layout.display, Display::Flex | Display::Grid));

	node.style.paint.z_index.filter(|_| positioned || is_item)
}

/// 画面に固定する要素かを返す。変形や `filter` のある祖先があれば、その祖先に固定するので含まない。
pub fn is_fixed_to_screen(tree: &Tree, id: NodeId) -> bool {
	let style = &tree.nodes[&id].style;

	style.layout.position == Position::Fixed
		&& (style.paint.top_layer
			|| !tree
				.path(id)
				.skip(1)
				.any(|id| tree.nodes[&id].style.paint.holds_fixed()))
}

/// 表示する子の要素を、`order` を反映した順に返す。
fn children(tree: &Tree, id: NodeId) -> Vec<NodeId> {
	let node = &tree.nodes[&id];
	let mut children: Vec<NodeId> = (node.children.iter().copied())
		.filter(|child| {
			let child = &tree.nodes[child];

			child.element().is_some() && child.style.layout.display != Display::None
		})
		.collect();

	if matches!(node.style.layout.display, Display::Flex | Display::Grid) {
		children.sort_by_key(|child| order(&tree.nodes[child].style));
	}

	children
}

/// 並べ替えの順番を返す。並びから外れた要素は並べ替えない。
fn order(style: &Style) -> i32 {
	match style.layout.is_out_of_flow() {
		true => 0,
		false => style.layout.order,
	}
}

impl<'a> Stacking<'a> {
	/// 画面に固定した要素を、描く範囲ごとに分ける。
	pub fn new(tree: &'a Tree) -> Self {
		let mut stacking = Self {
			tree,
			fixed: HashMap::new(),
			top: Vec::new(),
		};
		let is_shown = |id: &NodeId| {
			tree.path(*id).last() == tree.root
				&& (tree.path(*id)).all(|id| tree.nodes[&id].style.layout.display != Display::None)
				&& is_fixed_to_screen(tree, *id)
		};

		for id in tree.out_of_flow.iter().copied().filter(is_shown) {
			if tree.nodes[&id].style.paint.top_layer {
				let z = z_index(tree, &tree.nodes[&id]).unwrap_or(0);

				stacking.top.push(Layer {
					id,
					z,
					between: Vec::new(),
					fixed: true,
				});
				continue;
			}

			let anchor = stacking.anchor(id);

			stacking.fixed.entry(anchor).or_default().push(id);
		}

		// `out_of_flow` は番号の順なので、同じ `z-index` の間では後に作った要素が手前になる。
		stacking.top.sort_by_key(|layer| layer.z);

		for group in stacking.fixed.values_mut() {
			group.sort_by_key(|id| tree.nodes[id].style.paint.z_index.unwrap_or(0));
		}

		stacking
	}

	/// 固定した要素を描く位置を決める要素を返す。自分自身か、祖先の範囲。
	///
	/// 切り抜く要素の中にある範囲では、切り抜きの外に描けない。その範囲のすぐ手前に描く。
	fn anchor(&self, id: NodeId) -> NodeId {
		let mut anchor = id;

		for ancestor in self.tree.path(id).skip(1) {
			let node = &self.tree.nodes[&ancestor];

			if !is_context(self.tree, node) {
				continue;
			}

			if self.is_unclipped(ancestor) {
				break;
			}

			anchor = ancestor;
		}

		anchor
	}

	/// 要素が、どの祖先にも切り抜かれないかを返す。固定した祖先より外側は影響しない。
	/// 根の切り抜きは画面と同じ範囲なので、数えない。
	fn is_unclipped(&self, id: NodeId) -> bool {
		if is_fixed_to_screen(self.tree, id) {
			return true;
		}

		for ancestor in self.tree.path(id).skip(1) {
			let node = &self.tree.nodes[&ancestor];

			if node.style.clips() && node.parent.is_some() {
				return false;
			}

			if is_fixed_to_screen(self.tree, ancestor) {
				return true;
			}
		}

		true
	}

	/// 範囲の中の普通の並びで描く子を返す。
	pub fn in_flow(&self, id: NodeId) -> Vec<NodeId> {
		let mut children = children(self.tree, id);

		children.retain(|child| !self.is_layer(*child));
		children
	}

	/// 普通の並びとは別に描く要素かを返す。
	fn is_layer(&self, id: NodeId) -> bool {
		let node = &self.tree.nodes[&id];

		node.style.layout.position != Position::Static || is_context(self.tree, node)
	}

	/// 重ね合わせの範囲を作る要素かを返す。
	pub fn is_context(&self, id: NodeId) -> bool {
		is_context(self.tree, &self.tree.nodes[&id])
	}

	/// 範囲を作る要素 `id` の段を、奥から順に返す。`id` 自身の中身は、負の段と0以上の段の間に描く。
	pub fn layers(&self, id: NodeId) -> Vec<Layer> {
		let mut layers = Vec::new();

		self.collect(id, &mut Vec::new(), &mut layers);
		// 同じ `z-index` の間では、書かれた順を保つ。
		layers.sort_by_key(|layer| layer.z);

		if Some(id) == self.tree.root {
			layers.extend(self.top.iter().cloned());
		}

		layers
	}

	/// `id` の子孫から、段になる要素を集める。`between` は範囲を作る要素より内側の祖先。
	fn collect(&self, id: NodeId, between: &mut Vec<NodeId>, layers: &mut Vec<Layer>) {
		for child in children(self.tree, id) {
			let node = &self.tree.nodes[&child];
			let is_fixed = is_fixed_to_screen(self.tree, child);
			let z = z_index(self.tree, node).unwrap_or(0);

			if self.is_layer(child) && !is_fixed {
				layers.push(Layer {
					id: child,
					z,
					between: between.clone(),
					fixed: false,
				});
			}

			for fixed in self.fixed.get(&child).into_iter().flatten() {
				layers.push(Layer {
					id: *fixed,
					z,
					between: Vec::new(),
					fixed: true,
				});
			}

			if !is_context(self.tree, node) {
				between.push(child);
				self.collect(child, between, layers);
				between.pop();
			}
		}
	}
}
