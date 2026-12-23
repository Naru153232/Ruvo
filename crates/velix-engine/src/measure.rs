//! 行の大きさを SDK に知らせ、先の行の大きさが変わっても見えている位置を保つ。
//!
//! `data-velix-measure` を持つ要素は、配置した大きさが変わると `measure` で通知する。
//! `data-velix-anchor`(`x` か `y`)を持つスクロール要素は、見えている先頭の行を同じ位置に残す。
//! SDK の VirtualList が使う。

use std::collections::HashMap;

use serde_json::{Value, json};
use velix_platform::{JsEngine, NodeId, Platform, TextSystem};

use crate::engine::Engine;
use crate::tree::{Content, Node, Tree};

/// 配置の後にまとめて送る通知と、前に知らせた大きさ。
#[derive(Default)]
pub(crate) struct Measures {
	reported: HashMap<NodeId, (f32, f32)>,
	sizes: Vec<NodeId>,
	scrolls: Vec<NodeId>,
}

impl Measures {
	/// まだ送っていない通知があるかを返す。
	pub(crate) fn is_pending(&self) -> bool {
		!self.sizes.is_empty() || !self.scrolls.is_empty()
	}
}

/// 配置し直す前の、基準の行の位置。
pub(crate) struct Anchor {
	container: NodeId,
	row: NodeId,
	horizontal: bool,
	/// スクロール位置から見た行の先頭。
	offset: f32,
}

/// 要素の属性を返す。
fn prop<'a>(node: &'a Node, name: &str) -> Option<&'a Value> {
	match &node.content {
		Content::Element(data) => data.props.get(name),
		Content::Text(_) => None,
	}
}

/// 配置し直す前に、各スクロール要素で見えている先頭の行を覚える。
pub(crate) fn anchors(tree: &Tree) -> Vec<Anchor> {
	let mut anchors = Vec::new();

	for (&container, node) in &tree.nodes {
		let Some(axis) = prop(node, "data-velix-anchor").and_then(Value::as_str) else {
			continue;
		};
		let horizontal = axis == "x";
		let scroll = if horizontal {
			node.layout.scroll.x
		} else {
			node.layout.scroll.y
		};

		// 先頭にいるときは、中身が変わっても先頭を見せる。
		if scroll <= 0.0 {
			continue;
		}

		for &row in &node.children {
			let Some(child) = tree.get(row) else {
				continue;
			};

			if prop(child, "data-velix-measure").is_none() {
				continue;
			}

			let rect = child.layout.rect;
			let (start, size) = if horizontal {
				(rect.x, rect.width)
			} else {
				(rect.y, rect.height)
			};

			// 追加したばかりの行はまだ大きさがないため、基準にしない。
			if size > 0.0 && start + size > scroll {
				anchors.push(Anchor {
					container,
					row,
					horizontal,
					offset: start - scroll,
				});
				break;
			}
		}
	}

	anchors
}

impl<P: Platform, J: JsEngine, T: TextSystem> Engine<P, J, T> {
	/// 中身が縮んで戻したスクロール位置も、行の一覧には知らせる。
	pub(crate) fn note_clamped(&mut self, id: NodeId) {
		let anchored = self
			.tree
			.get(id)
			.is_some_and(|node| prop(node, "data-velix-anchor").is_some());

		if anchored {
			self.measures.scrolls.push(id);
		}
	}

	/// 基準の行が同じ位置に見えるように、スクロール位置を直す。
	pub(crate) fn restore_anchors(&mut self, anchors: Vec<Anchor>) {
		for anchor in anchors {
			let Some(row) = self.tree.get(anchor.row) else {
				continue;
			};
			let rect = row.layout.rect;
			let start = if anchor.horizontal { rect.x } else { rect.y };
			let next = (start - anchor.offset).max(0.0);
			let Some(node) = self.tree.get_mut(anchor.container) else {
				continue;
			};
			let scroll = if anchor.horizontal {
				&mut node.layout.scroll.x
			} else {
				&mut node.layout.scroll.y
			};

			if *scroll != next {
				*scroll = next;
				self.measures.scrolls.push(anchor.container);
			}
		}
	}

	/// 配置の後に、大きさが変わった行を集める。
	pub(crate) fn measure_rows(&mut self) {
		let nodes = &self.tree.nodes;

		self.measures
			.reported
			.retain(|id, _| nodes.contains_key(id));

		for (&id, node) in nodes {
			if prop(node, "data-velix-measure").is_none() {
				continue;
			}

			let size = (node.layout.rect.width, node.layout.rect.height);

			// 非表示の中の行は配置されない。大きさ 0 と伝えると、SDK が全件を作ってしまう。
			if size == (0.0, 0.0) {
				continue;
			}

			if self.measures.reported.insert(id, size) != Some(size) {
				self.measures.sizes.push(id);
			}
		}
	}

	/// 行の大きさ、直したスクロール位置の順に SDK へ知らせる。
	pub(crate) fn emit_measures(&mut self) {
		let mut sizes = std::mem::take(&mut self.measures.sizes);
		let scrolls = std::mem::take(&mut self.measures.scrolls);

		sizes.sort_unstable();
		sizes.dedup();

		for id in sizes {
			// 前の通知を受けたアプリが、消していることがある。
			let Some(node) = self.tree.get(id) else {
				continue;
			};
			let rect = node.layout.rect;

			self.emit(
				id,
				"measure",
				json!({ "width": rect.width, "height": rect.height }),
			);
		}

		for id in scrolls {
			let Some(node) = self.tree.get(id) else {
				continue;
			};
			let scroll = node.layout.scroll;

			self.emit(id, "scroll", json!({ "left": scroll.x, "top": scroll.y }));
		}
	}
}
