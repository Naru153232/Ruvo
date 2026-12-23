//! 支援技術に見せる要素の一覧を作る。

use velix_platform::{JsEngine, NodeId, Platform, Role, SemanticsNode, TextSystem};

use crate::css::style::Display;
use crate::engine::Engine;
use crate::hit::screen_rect;
use crate::input::is_disabled;
use crate::tree::{Content, Tree};

/// 要素の中の、隠していない文字をつなげて返す。
fn text_of(tree: &Tree, id: NodeId) -> String {
	let node = &tree.nodes[&id];
	match &node.content {
		Content::Text(text) => {
			let parent = node.parent.and_then(|parent| tree.get(parent));
			match parent.is_some_and(|parent| parent.style.text.hidden) {
				true => String::new(),
				false => text.clone(),
			}
		}
		Content::Element(_) if node.style.layout.display == Display::None => String::new(),
		Content::Element(_) => {
			let parts = node.children.iter().map(|child| text_of(tree, *child));
			parts.collect::<String>()
		}
	}
}

impl<P: Platform, J: JsEngine, T: TextSystem> Engine<P, J, T> {
	/// 支援技術から要素を操作する。古い一覧の ID で非表示の要素を押さない。
	pub fn accessibility_activate(&mut self, id: NodeId) -> bool {
		let Some(target) = self.semantics().into_iter().find(|node| node.id == id) else {
			return false;
		};
		if target.disabled || !matches!(target.role, Role::Button | Role::TextInput) {
			return false;
		}
		self.focus(Some(id), true);
		if target.role == Role::Button {
			self.press_button(id);
		}
		self.settle();
		true
	}

	/// 画面にある、読み上げや操作の対象を、表示の順に返す。
	pub fn semantics(&self) -> Vec<SemanticsNode> {
		let mut result = Vec::new();
		let mut stack: Vec<NodeId> = self.tree.root.into_iter().collect();
		while let Some(id) = stack.pop() {
			let node = &self.tree.nodes[&id];
			let Some(element) = node.element() else {
				continue;
			};
			if node.style.layout.display == Display::None {
				continue;
			}
			if node.style.text.hidden {
				// 隠した要素の中にも、見える要素を置ける。
				stack.extend(node.children.iter().rev());
				continue;
			}
			let role = match &*element.tag {
				"button" => Role::Button,
				"input" => Role::TextInput,
				"text" => Role::Text,
				"image" => Role::Image,
				_ => {
					stack.extend(node.children.iter().rev());
					continue;
				}
			};
			let attribute = |name| element.text(name).map(str::to_owned);
			let label = attribute("aria-label").unwrap_or_else(|| match role {
				Role::TextInput => attribute("placeholder").unwrap_or_default(),
				Role::Image => attribute("alt").unwrap_or_default(),
				_ => text_of(&self.tree, id).trim().to_owned(),
			});
			let secret = element.text("type") == Some("password");
			let editor = element.editor.as_ref().filter(|_| !secret);
			result.push(SemanticsNode {
				id,
				role,
				label,
				value: editor.map(|editor| editor.text().to_owned()),
				bounds: screen_rect(&self.tree, id),
				focused: self.tree.interaction.focus == Some(id),
				disabled: is_disabled(&self.tree, id),
			});
		}
		result
	}
}
