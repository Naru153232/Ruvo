//! 段落、選択範囲、入力欄の表示と、入力中の文字と表示位置の対応。

use std::rc::Rc;

use ruvo_platform::{
	Brush, Color, Command, Decoration, LinePlace, NodeId, Point, Rect, TextPosition,
};

use super::{Painter, content_rect};
use crate::css::style::Style;
use crate::edit::Editor;
use crate::hints::is_secure;
use crate::selection::{RunKey, selectable_parts};
use crate::text::{Enclosing, Run};
use crate::tree::Node;

/// 選んだ文字の背景色。
const SELECTION: Color = Color::rgba(0.23, 0.51, 0.96, 0.3);
/// 入力前の案内の濃さ。
const PLACEHOLDER_ALPHA: f32 = 0.5;

/// 文字の配置が作った命令の色を変える。
fn tint(command: &mut Command, color: Color) {
	match command {
		Command::Glyphs(run) => run.color = color,
		Command::Text(run) => run.style.color = color,
		Command::Fill { brush, .. } | Command::Stroke { brush, .. } => {
			*brush = Brush::Solid(color);
		}
		_ => {}
	}
}

impl Painter<'_> {
	/// 段落と、その中の選択範囲を描く。
	pub(super) fn run(&mut self, key: RunKey, run: &Run, origin: Point) {
		if let Some(layout) = &run.shown {
			let at = self.snap_point(Point {
				x: origin.x + run.rect.x,
				y: origin.y + run.rect.y,
			});
			let parts = self.enclosed(run, layout.as_ref(), at);

			for (id, style, rect) in &parts {
				self.decorations(&self.tree.nodes[id], style, *rect);
			}

			if let Some(range) = self.selected.get(&key).cloned() {
				let mut start = 0;

				// 入れ子の `Text` は、部分ごとに違う色を持てる。
				for &(end, color) in &run.selection_colors {
					let piece = range.start.max(start)..range.end.min(end);

					start = end;

					if piece.is_empty() {
						continue;
					}

					for piece in selectable_parts(self.tree, run, piece) {
						for part in layout.selection(piece) {
							self.fill(part.offset(at.x, at.y).into(), color.unwrap_or(SELECTION));
						}
					}
				}
			}

			let start = self.commands.len();

			layout.draw(at, &mut self.commands);

			if let Some(color) = run.tint {
				for command in &mut self.commands[start..] {
					tint(command, color);
				}
			}

			for (_, style, rect) in &parts {
				self.outline(style, *rect);
			}
		}
	}

	/// 段落の中の、見える要素の枠を行ごとに返す。行で分かれた所の枠線と角の丸みは除く。
	fn enclosed(
		&self,
		run: &Run,
		layout: &dyn ruvo_platform::TextLayout,
		at: Point,
	) -> Vec<(NodeId, Rc<Style>, Rect)> {
		let shown = |item: &Enclosing| {
			// 配置し直す前は、消えた要素が残っていることがある。
			let node = self.tree.get(item.id)?;

			(!node.style.text.hidden && node.style.paint.has_box(&node.style.layout))
				.then_some(node)
		};

		if run.boxes.iter().all(|item| shown(item).is_none()) {
			return Vec::new();
		}

		let parts = layout.boxes().into_iter().filter_map(|part| {
			let item = &run.boxes[part.index];
			let mut style = shown(item)?.style.clone();
			let base = run.rect.width;
			let layout = &style.layout;
			let outer = |side: usize| layout.padding[side].resolve(base) + layout.border[side];
			let margin = |side: usize| layout.margin[side].map_or(0.0, |size| size.resolve(base));
			let rtl = run.rtl;
			// 右から左へ書く段落では、右の端が始まりになる。
			let (left, right) = match rtl {
				true => (part.ends, part.starts),
				false => (part.starts, part.ends),
			};
			let left_margin = if left { margin(3) } else { 0.0 };
			let right_margin = if right { margin(1) } else { 0.0 };
			let rect = Rect::new(
				at.x + part.rect.x + left_margin,
				at.y + part.rect.y - outer(0),
				part.rect.width - left_margin - right_margin,
				part.rect.height + outer(0) + outer(2),
			);

			if !(left && right) {
				let cut = Rc::make_mut(&mut style);

				for (kept, side, corners) in [(left, 3, [0, 3]), (right, 1, [1, 2])] {
					if !kept {
						cut.layout.border[side] = 0.0;

						for corner in corners {
							cut.paint.radius[corner] = Default::default();
						}
					}
				}
			}

			Some((item.id, style, self.snap(rect)))
		});

		parts.collect()
	}

	/// 入力欄の文字、選択範囲、キャレットを描く。
	pub(super) fn input(&mut self, id: NodeId, node: &Node, style: &Style, rect: Rect) {
		let Some(element) = node.element() else {
			return;
		};
		let Some(editor) = &element.editor else {
			return;
		};
		let focused = self.tree.interaction.focus == Some(id);
		let inner = content_rect(node, rect);
		let shown = shown_text(element, editor.text());
		let (mut paragraph, width) = editor.paragraph(&shown, style);

		if shown.is_empty() {
			let placeholder = element.text("placeholder").unwrap_or_default();

			placeholder.clone_into(&mut paragraph.spans[0].text);

			match style.text.placeholder_color {
				Some(color) => paragraph.spans[0].style.color = color,
				None => paragraph.spans[0].style.color.a *= PLACEHOLDER_ALPHA,
			}
		} else if let (Some(range), true) = (editor.composing(), focused) {
			underline(&mut paragraph, shown_range(element, editor.text(), range));
		}

		let layout = self.text.layout(&paragraph, width);
		let origin = self.snap_point(text_origin(node, editor, inner, layout.size().height));

		// 複数行の欄は、`overflow` の指定で余白の外側を切り抜く。
		if !editor.is_multiline() {
			self.commands.push(Command::PushClip(inner.into()));
		}

		if focused {
			let selection = shown_range(element, editor.text(), editor.selection());

			for part in layout.selection(selection) {
				let color = style.text.selection_color.unwrap_or(SELECTION);

				self.fill(part.offset(origin.x, origin.y).into(), color);
			}
		}

		layout.draw(origin, &mut self.commands);

		if focused && self.caret_visible && editor.selection().is_empty() {
			let at = shown_range(element, editor.text(), editor.caret()..editor.caret()).start;
			let at = if editor.text().is_empty() { 0 } else { at };
			let position = TextPosition {
				offset: at,
				line_end: editor.at_line_end(),
			};
			let mut caret = layout.caret_at(position).offset(origin.x, origin.y);

			caret.width = 1.5;
			// 行の右端でも切れないようにする。
			caret.x = caret.x.min(inner.right() - caret.width);
			let caret = self.snap(caret);

			let color = style.text.caret_color.unwrap_or(style.color());

			self.fill(caret.into(), color);
		}

		if !editor.is_multiline() {
			self.commands.push(Command::PopClip);
		}
	}
}

/// 入力欄の文字の左上の位置を返す。1行の欄は縦の中央に、複数行の欄は上から並べる。
pub fn text_origin(node: &Node, editor: &Editor, inner: Rect, height: f32) -> Point {
	match editor.is_multiline() {
		true => Point {
			x: inner.x - node.layout.offset().x,
			y: inner.y - node.layout.offset().y,
		},
		false => Point {
			x: inner.x - editor.scroll,
			y: inner.y + (inner.height - height) / 2.0,
		},
	}
}

/// 画面に出す文字を返す。隠す欄では、1文字を1つの点にする。
pub fn shown_text(element: &crate::tree::ElementData, text: &str) -> String {
	match is_secure(element) {
		true => "•".repeat(text.chars().count()),
		false => text.to_owned(),
	}
}

/// 文字の範囲を、画面に出す文字の範囲にする。
pub fn shown_range(
	element: &crate::tree::ElementData,
	text: &str,
	range: std::ops::Range<usize>,
) -> std::ops::Range<usize> {
	let secure = is_secure(element);
	let convert = |offset: usize| match secure {
		true => text[..offset].chars().count() * "•".len(),
		false => offset,
	};

	convert(range.start)..convert(range.end)
}

/// 画面に出す文字の位置を、元の文字の位置にする。`shown_range` の逆。
pub fn source_offset(element: &crate::tree::ElementData, text: &str, shown: usize) -> usize {
	match is_secure(element) {
		true => {
			let index = shown.div_ceil("•".len());

			text.char_indices()
				.nth(index)
				.map_or(text.len(), |(at, _)| at)
		}
		false => shown,
	}
}

/// 変換中の範囲に下線を引く。
fn underline(paragraph: &mut ruvo_platform::Paragraph, range: std::ops::Range<usize>) {
	let span = paragraph.spans.remove(0);
	let part = |text: &str, underline: bool| {
		let mut style = span.style.clone();

		if underline {
			style.decorations.push(Decoration::new(LinePlace::Under));
		}

		ruvo_platform::Span {
			text: text.to_owned(),
			style,
		}
	};
	let parts = [
		part(&span.text[..range.start], false),
		part(&span.text[range.clone()], true),
		part(&span.text[range.end..], false),
	];
	let parts = parts.into_iter().filter(|span| !span.text.is_empty());

	paragraph.spans.extend(parts);
}
