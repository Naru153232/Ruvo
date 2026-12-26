//! 隣り合う文字列を1つの段落にまとめる。`text` の中の `text` は、同じ段落の書式の違う部分になる。

use std::rc::Rc;

use ruvo_platform::{Color, NodeId, Paragraph, Rect, Size, Span, TextLayout, TextSystem};

use crate::css::apply_text::opposite;
use crate::css::style::{Display, Outer, Style, WhiteSpace};
use crate::layout::Item;
use crate::tree::{Content, Node, NodeLayout, Tree};

/// 1つの段落。
pub struct Run {
	/// 元の要素と、その文字が段落の中で終わる位置。
	pub sources: Vec<(NodeId, usize)>,
	/// 選択の色が同じ部分の終わる位置と、その色。`None` は標準の色。
	pub selection_colors: Vec<(usize, Option<Color>)>,
	pub paragraph: Paragraph,
	/// 使った幅ごとの配置の結果。
	layouts: Vec<(Option<u32>, Rc<dyn TextLayout>)>,
	/// いま見せている配置。
	pub shown: Option<Rc<dyn TextLayout>>,
	/// 親の枠の左上を原点とする位置。
	pub rect: Rect,
	/// 配置した後に変わった色。`shown` が描く色の代わりに使う。
	pub tint: Option<Color>,
}

/// 段落になる前の、書式ごとの文字列。
struct Segment {
	id: NodeId,
	text: String,
	style: Rc<Style>,
}

/// 配置の結果として覚えておく幅の数。
const KEPT_LAYOUTS: usize = 4;

impl Run {
	/// 段落を `max_width` で配置する。同じ幅の結果は使い回す。
	pub fn layout(
		&mut self,
		text: &mut dyn TextSystem,
		max_width: Option<f32>,
	) -> Rc<dyn TextLayout> {
		let key = max_width.map(f32::to_bits);

		if let Some((_, layout)) = self.layouts.iter().find(|(width, _)| *width == key) {
			return layout.clone();
		}

		let layout = text.layout(&self.paragraph, max_width);

		if self.layouts.len() == KEPT_LAYOUTS {
			self.layouts.remove(0);
		}

		self.layouts.push((key, layout.clone()));
		layout
	}

	/// 折り返さないときの大きさを返す。
	pub fn natural_size(&mut self, text: &mut dyn TextSystem) -> Size {
		let size = self.layout(text, None).size();

		Size {
			// 端数の誤差で折り返さないように切り上げる。
			width: (size.width * 64.0).ceil() / 64.0,
			..size
		}
	}

	/// 要素の色を、並べ直さずに反映する。段落の色が1つでないときは何もせず `false` を返す。
	pub fn recolor(&mut self, tree: &Tree) -> bool {
		let old = self.paragraph.spans.iter().map(|span| span.style.color);
		let new = (self.sources.iter()).map(|(id, _)| tree.nodes[id].style.text.visible_color());
		let (Some(_), Some(color)) = (only_color(old), only_color(new)) else {
			return false;
		};

		for span in &mut self.paragraph.spans {
			span.style.color = color;
		}

		self.tint = Some(color);
		true
	}

	/// 段落の文字をつなげて返す。
	pub fn text(&self) -> String {
		self.paragraph
			.spans
			.iter()
			.map(|span| span.text.as_str())
			.collect()
	}

	/// 段落の中の位置にある文字列の、元の要素を返す。
	pub fn source_at(&self, offset: usize) -> Option<NodeId> {
		let found = self.sources.iter().find(|(_, end)| offset < *end);

		found.or(self.sources.last()).map(|(id, _)| *id)
	}
}

/// すべて同じ色なら、その色を返す。
fn only_color(mut colors: impl Iterator<Item = Color>) -> Option<Color> {
	let first = colors.next()?;

	colors.all(|color| color == first).then_some(first)
}

/// 子を、配置の単位に分ける。文字列の並びは段落にする。
///
/// 段落に入れた要素は自分では配置されないので、前に配置した結果が残らないように消す。
pub fn build_items(tree: &mut Tree, id: NodeId) -> (Vec<Item>, Vec<Run>) {
	let (items, runs, joined, dissolved) = split_children(tree, id);

	for child in joined {
		forget_layout(tree, child);
	}

	for child in dissolved {
		if let Some(node) = tree.get_mut(child) {
			node.layout = NodeLayout::default();
		}
	}

	(items, runs)
}

/// 段落に入れた要素と子孫の、配置の結果を消す。表示しない要素は、次に見せるときに配置し直す。
fn forget_layout(tree: &mut Tree, id: NodeId) {
	let mut stack = vec![id];

	while let Some(id) = stack.pop() {
		let Some(node) = tree.get_mut(id) else {
			continue;
		};

		if node.style.layout.display == Display::None {
			continue;
		}

		node.layout = NodeLayout::default();
		stack.extend(&node.children);
	}
}

/// 子を、書いた親と合わせて順に返す。`display: contents` の要素は、自分に続けて中の子も返す。
fn flat_children(tree: &Tree, id: NodeId) -> Vec<(NodeId, NodeId)> {
	let mut children = Vec::new();
	let mut stack = vec![(id, id)];

	while let Some((holder, child)) = stack.pop() {
		let node = &tree.nodes[&child];

		if child != id {
			children.push((holder, child));
		}

		if child == id || node.style.layout.display == Display::Contents {
			stack.extend(node.children.iter().rev().map(|inner| (child, *inner)));
		}
	}

	children
}

/// 子を分けた結果と、段落に入れた要素と、箱のない要素を返す。
fn split_children(tree: &Tree, id: NodeId) -> (Vec<Item>, Vec<Run>, Vec<NodeId>, Vec<NodeId>) {
	let node = &tree.nodes[&id];
	let mut items = Vec::new();
	let mut runs = Vec::new();
	let mut segments = Vec::new();
	let mut joined = Vec::new();
	let mut dissolved = Vec::new();
	let mut finish = |segments: &mut Vec<Segment>, items: &mut Vec<Item>| {
		if let Some(run) = build_run(&node.style, std::mem::take(segments)) {
			items.push(Item::Run(runs.len()));
			runs.push(run);
		}
	};

	for (holder, child) in flat_children(tree, id) {
		let child_node = &tree.nodes[&child];

		if is_inline(tree, node, child_node) {
			// 箱のない要素の文字は、その要素の書式で並べる。
			collect(
				tree,
				child,
				&tree.nodes[&holder].style,
				holder,
				&mut segments,
			);

			if child_node.element().is_some() {
				joined.push(child);
			}
		} else if child_node.style.layout.display == Display::Contents {
			// 子の位置の原点になるので、前の配置の結果を残さない。
			dissolved.push(child);
		} else if child_node.style.layout.display != Display::None {
			finish(&mut segments, &mut items);
			items.push(Item::Node(child));
		}
	}

	finish(&mut segments, &mut items);
	(items, runs, joined, dissolved)
}

/// 段落の一部になるかを返す。表示しない要素は段落を分けないので、中を調べない。
fn is_inline(tree: &Tree, parent: &Node, node: &Node) -> bool {
	match node.content {
		Content::Text(_) => true,
		Content::Element(_) if node.style.layout.display == Display::None => true,
		// 中の子を、親の子として別に調べる。
		Content::Element(_) if node.style.layout.display == Display::Contents => {
			parent.style.layout.outer == Outer::Inline
				&& (node.children.iter()).all(|child| is_inline(tree, parent, &tree.nodes[child]))
		}
		Content::Element(_) => {
			let layout = &node.style.layout;
			// `<Text>` の中の `<Text>` と、ブロックの中の `display: inline` の要素。
			let nested = parent.tag() == "text" || parent.style.layout.outer == Outer::Inline;
			let in_text = nested && node.tag() == "text" && layout.outer != Outer::InlineBox;
			let inline =
				layout.outer == Outer::Inline && parent.style.layout.display == Display::Block;

			(in_text || inline)
				&& !layout.is_out_of_flow()
				&& (node.children.iter()).all(|child| is_inline(tree, node, &tree.nodes[child]))
		}
	}
}

/// 文字列を、書かれた順に集める。
fn collect(
	tree: &Tree,
	id: NodeId,
	style: &Rc<Style>,
	source: NodeId,
	segments: &mut Vec<Segment>,
) {
	let node = &tree.nodes[&id];

	match &node.content {
		Content::Text(text) => segments.push(Segment {
			id: source,
			text: text.clone(),
			style: style.clone(),
		}),
		Content::Element(_) if node.style.layout.display == Display::None => {}
		Content::Element(_) => {
			for child in &node.children {
				collect(tree, *child, &node.style, id, segments);
			}
		}
	}
}

/// 空白をまとめて段落を作る。見える文字がなければ `None`。
fn build_run(container: &Style, segments: Vec<Segment>) -> Option<Run> {
	let mut spans: Vec<Span> = Vec::new();
	let mut sources = Vec::new();
	let mut selection_colors: Vec<(usize, Option<Color>)> = Vec::new();
	let mut end = 0;
	// 行の先頭では空白を捨てるので、空白の直後と同じに扱う。
	let mut after_space = true;

	for Segment { id, text, style } in segments {
		let text = collapse(&text, style.text.white_space, &mut after_space);

		end += text.len();
		sources.push((id, end));

		match selection_colors.last_mut() {
			Some(last) if last.1 == style.text.selection_color => last.0 = end,
			_ => selection_colors.push((end, style.text.selection_color)),
		}

		let mut font = style.text.scaled_font();

		font.color = style.text.visible_color();

		spans.push(Span { text, style: font });
	}

	if !keeps_spaces(container.text.white_space) {
		let last = spans.iter_mut().rev().find(|span| !span.text.is_empty())?;

		if last.text.ends_with(' ') {
			last.text.pop();
			end -= 1;
			sources
				.iter_mut()
				.for_each(|source| source.1 = source.1.min(end));
		}
	}

	let last = spans.iter_mut().rev().find(|span| !span.text.is_empty())?;

	// 段落を閉じる改行は、次の行を作らない。
	if last.text.ends_with('\n') {
		last.text.pop();
		end -= 1;

		if last.text.ends_with('\r') {
			last.text.pop();
			end -= 1;
		}

		sources
			.iter_mut()
			.for_each(|source| source.1 = source.1.min(end));
	}

	// 改行だけの段落も、1行の高さを持つ。
	let last = last.clone();

	spans.retain(|span| !span.text.is_empty());

	if spans.is_empty() {
		spans.push(last);
	}

	let wrap = !matches!(
		container.text.white_space,
		WhiteSpace::NoWrap | WhiteSpace::Pre
	);

	Some(Run {
		sources,
		selection_colors,
		paragraph: Paragraph {
			spans,
			align: match container.text.rtl {
				true => opposite(container.text.align),
				false => container.text.align,
			},
			wrap,
			ellipsis: match container.paint.line_clamp {
				Some((_, ellipsis)) => ellipsis,
				None => container.paint.ellipsis && !wrap,
			},
			max_lines: container.paint.line_clamp.map(|(lines, _)| lines),
			tabs: container.text.tabs(),
		},
		layouts: Vec::new(),
		shown: None,
		rect: Rect::default(),
		tint: None,
	})
}

/// 空白をそのまま残す指定かを返す。
fn keeps_spaces(white_space: WhiteSpace) -> bool {
	matches!(white_space, WhiteSpace::Pre | WhiteSpace::PreWrap)
}

/// 続いた空白を1つにする。
fn collapse(text: &str, white_space: WhiteSpace, after_space: &mut bool) -> String {
	if keeps_spaces(white_space) {
		*after_space = text.ends_with([' ', '\n', '\t']);
		return text.to_owned();
	}

	let mut result = String::with_capacity(text.len());

	for character in text.chars() {
		match character {
			'\n' if white_space == WhiteSpace::PreLine => {
				if result.ends_with(' ') {
					result.pop();
				}

				result.push('\n');
				*after_space = true;
			}
			' ' | '\n' | '\r' | '\t' => {
				if !*after_space {
					result.push(' ');
				}

				*after_space = true;
			}
			_ => {
				result.push(character);
				*after_space = false;
			}
		}
	}

	result
}

#[cfg(test)]
mod tests {
	use super::*;

	/// 空白の扱いを `white-space` ごとに確認する。
	#[test]
	fn whitespace_is_collapsed_by_mode() {
		let run = |text: &str, mode| collapse(text, mode, &mut true);

		assert_eq!(run("  a \n b ", WhiteSpace::Normal), "a b ");
		assert_eq!(run(" a \n  b", WhiteSpace::PreLine), "a\nb");
		assert_eq!(run(" a \n b", WhiteSpace::PreWrap), " a \n b");
	}
}
