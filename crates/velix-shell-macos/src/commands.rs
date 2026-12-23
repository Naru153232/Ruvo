//! AppKit の編集コマンドを、Engine の編集の命令に直す。
//!
//! 主な機能
//! - NSStandardKeyBindingResponding のセレクターへの対応
//!
//! キーとコマンドの対応は AppKit が決めるので、利用者が変えたキー割り当てもそのまま使える。

use velix_engine::{EditCommand, Motion};

/// 選択範囲を広げるコマンドの末尾。
const EXTEND: &str = "AndModifySelection:";

/// セレクターの名前を命令の並びに直す。対応しないものは空になる。
///
/// `selected` は、選択中の文字があるかを表す。
pub fn edit_commands(selector: &str, selected: bool) -> Vec<EditCommand> {
	let delete_to = |to| {
		if selected {
			vec![EditCommand::Delete]
		} else {
			vec![EditCommand::Move { to, extend: true }, EditCommand::Delete]
		}
	};

	match selector {
		"deleteBackward:" | "deleteBackwardByDecomposingPreviousCharacter:" => {
			vec![EditCommand::Backspace]
		}
		"deleteForward:" => vec![EditCommand::Delete],
		"deleteWordBackward:" => vec![EditCommand::DeleteWordBackward],
		"deleteWordForward:" => delete_to(Motion::WordRight),
		"deleteToBeginningOfLine:" | "deleteToBeginningOfParagraph:" => {
			vec![EditCommand::DeleteToStart]
		}
		"deleteToEndOfLine:" | "deleteToEndOfParagraph:" => delete_to(Motion::End),
		"selectAll:" => vec![EditCommand::SelectAll],
		_ => {
			let (name, extend) = match selector.strip_suffix(EXTEND) {
				Some(name) => (name, true),
				None => (selector.trim_end_matches(':'), false),
			};
			let to = motion(name);

			to.map(|to| EditCommand::Move { to, extend })
				.into_iter()
				.collect()
		}
	}
}

/// 移動のコマンドの行き先を返す。1行の欄なので、上は先頭、下は末尾になる。
fn motion(name: &str) -> Option<Motion> {
	Some(match name {
		"moveLeft" | "moveBackward" => Motion::Left,
		"moveRight" | "moveForward" => Motion::Right,
		"moveWordLeft" | "moveWordBackward" => Motion::WordLeft,
		"moveWordRight" | "moveWordForward" => Motion::WordRight,
		"moveUp"
		| "pageUp"
		| "moveParagraphBackward"
		| "moveToLeftEndOfLine"
		| "moveToBeginningOfLine"
		| "moveToBeginningOfParagraph"
		| "moveToBeginningOfDocument" => Motion::Start,
		"moveDown"
		| "pageDown"
		| "moveParagraphForward"
		| "moveToRightEndOfLine"
		| "moveToEndOfLine"
		| "moveToEndOfParagraph"
		| "moveToEndOfDocument" => Motion::End,
		_ => return None,
	})
}
