//! 編集コマンドとマウスの解釈を確認する。

use ruvo_engine::{EditCommand, Motion};
use ruvo_platform::PointerButton;
use ruvo_shell_macos::commands::edit_commands;
use ruvo_shell_macos::mouse::{Buttons, wheel_delta};

/// 移動の命令を作る。
fn moves(to: Motion, extend: bool) -> Vec<EditCommand> {
	vec![EditCommand::Move { to, extend }]
}

/// AppKit の標準のキー割り当てが送るコマンドを、Engine の命令にする。
#[test]
fn maps_editing_selectors() {
	let commands = |name| edit_commands(name, false);

	assert_eq!(commands("deleteBackward:"), [EditCommand::Backspace]);
	assert_eq!(commands("deleteForward:"), [EditCommand::Delete]);
	assert_eq!(
		commands("deleteWordBackward:"),
		[EditCommand::DeleteWordBackward]
	);
	assert_eq!(
		commands("deleteToBeginningOfLine:"),
		[EditCommand::DeleteToStart]
	);
	assert_eq!(commands("selectAll:"), [EditCommand::SelectAll]);
	assert_eq!(commands("moveLeft:"), moves(Motion::Left, false));
	assert_eq!(
		commands("moveRightAndModifySelection:"),
		moves(Motion::Right, true)
	);
	assert_eq!(commands("moveWordLeft:"), moves(Motion::WordLeft, false));
	assert_eq!(
		commands("moveToEndOfParagraphAndModifySelection:"),
		moves(Motion::End, true)
	);
}

/// 上下は行の移動、文書の端は文字全体の端への移動になる。
#[test]
fn vertical_moves_keep_their_meaning() {
	assert_eq!(edit_commands("moveUp:", false), moves(Motion::Up, false));
	assert_eq!(
		edit_commands("moveDownAndModifySelection:", false),
		moves(Motion::Down, true)
	);
	assert_eq!(
		edit_commands("moveToEndOfDocument:", false),
		moves(Motion::TextEnd, false)
	);
}

/// Engine に1つの命令がない削除は、選択してから消す。選択中なら選択範囲だけを消す。
#[test]
fn forward_deletes_select_first() {
	let mut expected = moves(Motion::End, true);

	expected.push(EditCommand::Delete);
	assert_eq!(edit_commands("deleteToEndOfLine:", false), expected);
	assert_eq!(
		edit_commands("deleteToEndOfLine:", true),
		[EditCommand::Delete]
	);
}

/// 改行は Engine に任せ、知らないコマンドは何もしない。
#[test]
fn ignores_other_selectors() {
	assert_eq!(
		edit_commands("insertNewline:", false),
		[EditCommand::InsertNewline]
	);
	assert!(edit_commands("noop:", false).is_empty());
}

/// 1つ押している間は、ほかのボタンを無視する。
#[test]
fn one_button_at_a_time() {
	let mut buttons = Buttons::default();

	assert_eq!(buttons.press(0, false), Some(PointerButton::Primary));
	assert!(buttons.is_held());
	assert_eq!(buttons.press(1, false), None);
	assert_eq!(buttons.release(1), None);
	assert_eq!(buttons.release(0), Some(PointerButton::Primary));
	assert!(!buttons.is_held());
	assert_eq!(buttons.release(0), None);
	assert_eq!(buttons.press(2, false), Some(PointerButton::Middle));
}

/// 離した通知が届かないときは、押していたボタンを返して忘れ、次のクリックを受け付ける。
#[test]
fn forgets_a_lost_button() {
	let mut buttons = Buttons::default();

	assert_eq!(buttons.cancel(), None);
	buttons.press(1, false);
	assert_eq!(buttons.cancel(), Some(PointerButton::Secondary));
	assert!(!buttons.is_held());
	assert_eq!(buttons.release(1), None);
	assert_eq!(buttons.press(0, false), Some(PointerButton::Primary));
}

/// Control を押しながらのクリックは右クリックになる。途中で Control を離しても変わらない。
#[test]
fn control_click_is_secondary() {
	let mut buttons = Buttons::default();

	assert_eq!(buttons.press(0, true), Some(PointerButton::Secondary));
	assert_eq!(buttons.current(), PointerButton::Secondary);
	assert_eq!(buttons.release(0), Some(PointerButton::Secondary));
}

/// 進む・戻るなどの追加のボタンは使わない。
#[test]
fn ignores_extra_buttons() {
	assert_eq!(Buttons::default().press(3, false), None);
}

/// AppKit と Engine では向きが逆になる。行単位のホイールはピクセルに直す。
#[test]
fn converts_wheel_deltas() {
	assert_eq!(wheel_delta(3.0, -10.0, true), (-3.0, 10.0));
	assert_eq!(wheel_delta(0.0, 1.0, false), (0.0, -16.0));
}
