//! 支援技術に知らせるフォーカスの移動を確認する。

use velix_platform::{Rect, Role, SemanticsNode};
use velix_shell_macos::focus::{focused, moved};

/// ボタンを並べ、`focus` の要素だけにフォーカスを置く。
fn buttons(ids: &[u64], focus: Option<u64>) -> Vec<SemanticsNode> {
	let button = |id: &u64| SemanticsNode {
		id: *id as _,
		role: Role::Button,
		label: "同じ名前".to_owned(),
		value: None,
		bounds: Rect::default(),
		focused: focus == Some(*id),
		disabled: false,
		pressable: true,
		state: Default::default(),
	};

	ids.iter().map(button).collect()
}

/// Tab キーで隣へ移ったときは、移った先を知らせる。
#[test]
fn reports_the_new_element() {
	let (first, second) = (buttons(&[1, 2], Some(1)), buttons(&[1, 2], Some(2)));

	assert_eq!(moved(&first, &second), Some(Some(2)));
	assert_eq!(focused(&second), Some(2));
}

/// 文字や並びだけが変わったときに読み上げをやり直さない。
#[test]
fn stays_quiet_while_the_focus_is_kept() {
	assert_eq!(
		moved(&buttons(&[1, 2], Some(1)), &buttons(&[2, 1, 3], Some(1))),
		None
	);
	assert_eq!(moved(&buttons(&[1], None), &buttons(&[1, 2], None)), None);
}

/// フォーカスのある要素が消えたら、どこにもないことを知らせる。
#[test]
fn reports_a_removed_element() {
	assert_eq!(
		moved(&buttons(&[1, 2], Some(1)), &buttons(&[2], None)),
		Some(None)
	);
}
