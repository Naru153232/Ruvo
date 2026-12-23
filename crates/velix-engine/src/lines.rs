//! 複数行の入力欄で、行ごとの移動とスクロールを行う。行の位置は、文字を配置した結果から求める。

use velix_platform::{
	JsEngine, NodeId, Platform, Point, Rect, TextLayout, TextPosition, TextSystem,
};

use crate::edit::{EditCommand, Motion};
use crate::engine::Engine;

/// 行の端より外側を指す、横の位置。
const OUTSIDE: f32 = 1e6;

/// 行ごとの移動の行き先と、続けて上下に動くときに保つ横の位置を返す。`before` は、続けて動いて
/// いるときの横の位置。行によらない移動では `None`。
fn line_target(
	layout: &dyn TextLayout,
	caret: Rect,
	len: usize,
	to: Motion,
	before: Option<f32>,
) -> Option<(TextPosition, Option<f32>)> {
	let middle = caret.y + caret.height / 2.0;
	let column = before.unwrap_or(caret.x);
	let at = |x, y| layout.position_at(Point { x, y });
	let edge = |offset| TextPosition {
		offset,
		line_end: false,
	};

	Some(match to {
		Motion::Start => (at(-OUTSIDE, middle), None),
		Motion::End => (at(OUTSIDE, middle), None),
		Motion::Up if middle - caret.height < 0.0 => (edge(0), Some(column)),
		Motion::Up => (at(column, middle - caret.height), Some(column)),
		Motion::Down if middle + caret.height > layout.size().height => (edge(len), Some(column)),
		Motion::Down => (at(column, middle + caret.height), Some(column)),
		_ => return None,
	})
}

impl<P: Platform, J: JsEngine, T: TextSystem> Engine<P, J, T> {
	/// 複数行の欄で、行の位置を使う命令を実行する。それ以外の命令なら何もせずに `false` を返す。
	pub(crate) fn edit_lines(&mut self, command: EditCommand) -> bool {
		let (to, extend) = match command {
			EditCommand::Move { to, extend } => (to, extend),
			EditCommand::DeleteToStart => (Motion::Start, false),
			_ => return false,
		};

		self.refresh_input_focus();

		let Some(id) = self.focused_input() else {
			return false;
		};
		let Some((position, column)) = self.line_target(id, to) else {
			return false;
		};

		self.edit_focused(|editor| {
			if command != EditCommand::DeleteToStart {
				editor.move_to(position, extend, column);
				return;
			}

			let start = position.offset;

			// 行の先頭では、前の行とつなげる。
			if !editor.selection().is_empty() || start >= editor.caret() {
				editor.run(EditCommand::Backspace);
			} else {
				editor.replace(Some(start..editor.caret()), "");
			}
		});
		true
	}

	/// 複数行の欄のキャレットから、移動の行き先を求める。
	fn line_target(&mut self, id: NodeId, to: Motion) -> Option<(TextPosition, Option<f32>)> {
		let (layout, _, _) = self.input_layout(id)?;
		let editor = self.tree.get(id)?.element()?.editor.as_ref()?;

		if !editor.is_multiline() {
			return None;
		}

		let caret = layout.caret_at(TextPosition {
			offset: editor.caret(),
			line_end: editor.at_line_end(),
		});

		line_target(&*layout, caret, editor.text().len(), to, editor.column())
	}

	/// 編集した後に、キャレットが見えるまで欄の中をスクロールする。
	pub(crate) fn reveal_caret(&mut self, id: NodeId) {
		if !std::mem::take(&mut self.input.reveal_caret) {
			return;
		}

		let Some(caret) = self.caret_rect(id) else {
			return;
		};
		let Some((_, _, view)) = self.input_layout(id) else {
			return;
		};

		// 欄がキャレットより低いときは、上端を合わせる。
		let shift = |start: f32, end: f32, from: f32, to: f32| match () {
			_ if start < from => start - from,
			_ if end > to => (end - to).min(start - from),
			_ => 0.0,
		};

		self.scroll_node(
			id,
			Point {
				x: shift(caret.x, caret.right(), view.x, view.right()),
				y: shift(caret.y, caret.bottom(), view.y, view.bottom()),
			},
		);
	}
}
