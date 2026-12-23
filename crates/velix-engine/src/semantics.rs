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
		Content::Element(element)
			if element.flag("aria-hidden") || node.style.layout.display == Display::None =>
		{
			String::new()
		}
		Content::Element(_) => {
			let parts = node.children.iter().map(|child| text_of(tree, *child));
			parts.collect::<String>()
		}
	}
}

impl<P: Platform, J: JsEngine, T: TextSystem> Engine<P, J, T> {
	/// 「閉じる」を求めた要素が現在の画面の所属であり、実際に画面が変わったときだけ成功する。
	pub fn accessibility_escape(&mut self, id: NodeId) -> bool {
		self.refresh_input_focus();
		let Some(screen) = self.back_target() else {
			return false;
		};
		if !self.tree.path(id).any(|ancestor| ancestor == screen)
			|| !self.semantics().iter().any(|node| node.id == id)
		{
			return false;
		}
		self.go_back();
		self.back_target() != Some(screen)
	}

	/// 支援技術から要素を操作する。古い一覧の ID で非表示の要素を押さない。
	pub fn accessibility_activate(&mut self, id: NodeId) -> bool {
		self.refresh_input_focus();
		let target = self.semantics().into_iter().find(|node| {
			node.id == id && !node.disabled && matches!(node.role, Role::Button | Role::TextInput)
		});
		let mut activated = false;
		if let Some(target) = target {
			self.focus(Some(id), true);
			// フォーカスの通知中にアプリが別の画面を表示する場合がある。
			self.refresh_input_focus();
			activated = self.tree.interaction.focus == Some(id)
				&& self.semantics().iter().any(|node| node.id == id);
			if activated && target.role == Role::Button {
				self.press_button(id);
			}
		}
		self.settle();
		activated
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
			if element.flag("aria-hidden") || node.style.layout.display == Display::None {
				continue;
			}
			if node.style.text.hidden {
				// 隠した要素の中にも、見える要素を置ける。
				stack.extend(node.children.iter().rev());
				continue;
			}
			let role = match &*element.tag {
				"button" => Role::Button,
				"input" | "textarea" => Role::TextInput,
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

/// Web と Android の支援技術へ渡す、プラットフォーム非依存の表示内容。
/// JS の数値で 64 ビット ID が丸められることを避けるため、ID だけは十進文字列にする。
#[derive(serde::Serialize)]
struct AccessibleElement<'a> {
	id: String,
	role: &'static str,
	label: &'a str,
	value: Option<&'a str>,
	bounds: [f32; 4],
	focused: bool,
	disabled: bool,
}

/// パスワードなど、共通の読み上げ一覧に存在しない情報は外へ出さない。
pub fn encode_semantics(nodes: &[SemanticsNode]) -> serde_json::Result<String> {
	use serde::Serializer;
	let mut output = Vec::new();
	let mut writer = serde_json::Serializer::new(&mut output);
	writer.collect_seq(nodes.iter().map(|node| {
		let rect = node.bounds;
		AccessibleElement {
			id: node.id.to_string(),
			role: match node.role {
				Role::Button => "button",
				Role::TextInput => "textbox",
				Role::Text => "text",
				Role::Image => "img",
			},
			label: &node.label,
			value: node.value.as_deref(),
			bounds: [rect.x, rect.y, rect.width, rect.height],
			focused: node.focused,
			disabled: node.disabled,
		}
	}))?;
	Ok(String::from_utf8(output).expect("serde_json の出力は UTF-8"))
}

#[cfg(test)]
mod tests {
	use super::*;

	/// JS の安全な整数の範囲を超えても ID とラベルを失わない。
	#[test]
	fn preserves_identity_and_unicode() {
		let node = SemanticsNode {
			id: u64::MAX,
			role: Role::Button,
			label: "増やす <＋>".into(),
			value: None,
			bounds: Default::default(),
			focused: true,
			disabled: false,
		};
		let data: serde_json::Value =
			serde_json::from_str(&encode_semantics(&[node]).unwrap()).unwrap();
		assert_eq!(data[0]["id"], u64::MAX.to_string());
		assert_eq!(data[0]["role"], "button");
		assert_eq!(data[0]["label"], "増やす <＋>");
		assert!(data[0]["value"].is_null());
	}
}
