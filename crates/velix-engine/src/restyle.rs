//! 印の付いた要素のスタイルを計算し直し、動きを始め、進める。

use std::collections::HashSet;
use std::rc::Rc;

use velix_platform::{NodeId, Time, Viewport};

use crate::css::cascade::{StyleSet, apply_one};
use crate::css::style::{Display, Style};
use crate::motion::{Frame, PROPERTIES, covers};
use crate::tree::{Content, ElementRef, Tree};

/// 根から数えて、表示する要素の深さの上限。配置、描画、当たり判定は子を再帰でたどるので、
/// スタックの小さいスレッド(1 MiB)でもあふれない深さにする。
const MAX_DEPTH: usize = 256;

/// スタイルの計算に使うもの。
pub struct Restyler<'a> {
	pub tree: &'a mut Tree,
	pub styles: &'a StyleSet,
	pub viewport: &'a Viewport,
	pub now: Time,
}

impl Restyler<'_> {
	/// 印の付いた要素と、その子孫を計算し直す。
	pub fn run(&mut self) {
		let marked = std::mem::take(&mut self.tree.restyle).into_iter();
		let root = self.tree.root;
		let mut marked: Vec<_> = marked
			.filter(|id| self.tree.is_shown(*id))
			.map(|id| {
				let outer = self.tree.path(id).take_while(|id| Some(*id) != root);

				(outer.count(), id)
			})
			.collect();

		// 子は親の値を継承するので、根に近いものから計算する。
		marked.sort_unstable();
		let mut done = HashSet::new();

		for (depth, id) in marked {
			self.subtree(id, depth, &mut done);
		}
	}

	/// 動いている要素を、いまの時刻まで進める。まだ続くものがあるかを返す。
	pub fn advance(&mut self) -> bool {
		let mut running = false;

		for id in self.tree.moving.clone() {
			let Some(node) = self.tree.get_mut(id) else {
				continue;
			};
			let (shown, continues) = node.motion.sample(&node.base, self.now);
			let inherited = node.style.text != shown.text;
			let children = node.children.clone();

			self.show(id, shown);

			if inherited {
				self.tree.restyle.extend(children);
			}

			if !continues {
				self.tree.moving.remove(&id);
			}

			running |= continues;
		}

		running
	}

	/// 1つの要素と子孫を計算し直す。`depth` は根からの深さ。
	fn subtree(&mut self, id: NodeId, depth: usize, done: &mut HashSet<NodeId>) {
		let mut stack = vec![(id, depth)];

		while let Some((id, depth)) = stack.pop() {
			let Some(node) = self.tree.get(id) else {
				continue;
			};

			if matches!(node.content, Content::Text(_)) || !done.insert(id) {
				continue;
			}

			let children = node.children.iter().rev();

			stack.extend(children.map(|child| (*child, depth + 1)));
			self.element(id, depth);
		}
	}

	/// 1つの要素を計算し直す。深すぎる要素は、異常終了を避けるために表示しない。
	fn element(&mut self, id: NodeId, depth: usize) {
		let node = &self.tree.nodes[&id];
		let parent = node
			.parent
			.map(|parent| self.tree.nodes[&parent].style.clone());
		let parent = parent.unwrap_or_default();
		let root_size = self.root_font_size(id);
		let inline = &node.element().expect("文字列は渡されない").inline;
		let element = ElementRef {
			tree: self.tree,
			id,
		};
		let mut new = self
			.styles
			.compute(element, inline, &parent, root_size, self.viewport);

		if depth > MAX_DEPTH {
			new.layout.display = Display::None;
			self.tree.warn_too_deep(MAX_DEPTH);
		}

		// `@keyframes` だけが変わることもあるので、アニメーションのある要素は続ける。
		let animates = !new.motion.animations.is_empty();

		if node.styled && !animates && *node.base == new {
			return;
		}

		let new = Rc::new(new);
		let (old, shown, styled) = (node.base.clone(), node.style.clone(), node.styled);
		let mut motion =
			std::mem::take(&mut self.tree.nodes.get_mut(&id).expect("確認済み").motion);
		let reduced = self.viewport.reduced_motion;

		if styled && !reduced {
			motion.start_transitions(&old, &new, &shown, self.now);
		}

		let animations = if reduced {
			&[][..]
		} else {
			&new.motion.animations[..]
		};

		motion.set_animations(animations, self.now, |name| {
			self.frames(name, &new, &parent, root_size)
		});
		let (shown, continues) = motion.sample(&new, self.now);

		// 終わったアニメーションは、`forwards` の結果を保つために `motion` には残る。
		match continues {
			true => self.tree.moving.insert(id),
			false => self.tree.moving.remove(&id),
		};
		let node = self.tree.nodes.get_mut(&id).expect("確認済み");

		(node.motion, node.base, node.styled) = (motion, new, true);
		self.show(id, shown);
	}

	/// 根の文字の大きさを返す。根自身を計算しているときは `None`。
	fn root_font_size(&self, id: NodeId) -> Option<f32> {
		let root = self.tree.root.filter(|root| *root != id)?;

		Some(self.tree.nodes[&root].style.text.font.size)
	}

	/// 名前の一致するキーフレームを、この要素での値にする。
	fn frames(
		&self,
		name: &str,
		base: &Style,
		parent: &Style,
		root_size: Option<f32>,
	) -> Option<Vec<Frame>> {
		let keyframes = self.styles.keyframes(name)?;
		let frames = keyframes.frames.iter().map(|(at, declarations)| {
			let mut style = base.clone();

			for declaration in declarations.iter() {
				apply_one(&mut style, declaration, parent, root_size, self.viewport);
			}

			let written = |property: &str| declarations.iter().any(|d| covers(&d.name, property));
			let properties = (0..PROPERTIES.len())
				.filter(|index| written(PROPERTIES[*index].name))
				.collect();

			Frame {
				at: *at,
				style,
				properties,
			}
		});

		Some(frames.collect())
	}

	/// 見せるスタイルを入れ替え、配置に影響する違いがあれば印を付ける。
	fn show(&mut self, id: NodeId, shown: Rc<Style>) {
		let node = self.tree.nodes.get_mut(&id).expect("呼び出し元で確認済み");
		let old = std::mem::replace(&mut node.style, shown.clone());

		if shown.layout.is_out_of_flow() {
			self.tree.out_of_flow.insert(id);
		} else {
			self.tree.out_of_flow.remove(&id);
		}

		if old.text != shown.text || old.paint.ellipsis != shown.paint.ellipsis {
			let node = self.tree.nodes.get_mut(&id).expect("呼び出し元で確認済み");

			node.layout.cache.items = None;

			match node.tag() == "text" {
				true => self.tree.invalidate_runs(id),
				false => self.tree.mark_layout(id),
			}
		}

		if old.layout.display != shown.layout.display
			|| old.layout.is_out_of_flow() != shown.layout.is_out_of_flow()
		{
			self.tree.invalidate_runs(id);
		} else if old.layout != shown.layout {
			self.tree.mark_layout(id);
		}
	}
}
