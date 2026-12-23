//! 物理キーの名前の変換を確認する。

use velix_platform::Modifiers;
use velix_shell_android::keys;

/// 番号の範囲の両端と、離れた番号が正しいキーに対応する。
#[test]
fn maps_codes() {
	let expected = [
		(7, "Digit0"),
		(16, "Digit9"),
		(19, "ArrowUp"),
		(29, "KeyA"),
		(54, "KeyZ"),
		(66, "Enter"),
		(67, "Backspace"),
		(76, "Slash"),
		(112, "Delete"),
		(122, "Home"),
		(131, "F1"),
		(142, "F12"),
		(144, "Numpad0"),
		(153, "Numpad9"),
		(160, "NumpadEnter"),
		(214, "Convert"),
	];

	for (key_code, name) in expected {
		assert_eq!(keys::code(key_code).as_deref(), Some(name), "{key_code}");
	}

	// 音量や電源は OS に任せる。
	assert_eq!(keys::code(24), None);
	assert_eq!(keys::code(-1), None);
}

/// 文字を入力しないキーは名前に、入力するキーは文字になる。
#[test]
fn builds_keys() {
	let key = |code, unicode| keys::event(code, unicode, 0, true, 0).map(|event| event.key);

	assert_eq!(key(29, 'a' as i32).as_deref(), Some("a"));
	assert_eq!(key(62, ' ' as i32).as_deref(), Some(" "));
	assert_eq!(key(66, '\n' as i32).as_deref(), Some("Enter"));
	assert_eq!(key(160, '\n' as i32).as_deref(), Some("Enter"));
	assert_eq!(key(59, 0).as_deref(), Some("Shift"));
	assert_eq!(key(114, 0).as_deref(), Some("Control"));
	assert_eq!(key(29, 0).as_deref(), Some("a"));
	assert_eq!(key(158, 0).as_deref(), Some("Unidentified"));
}

/// 修飾キーと繰り返しを読み取る。
#[test]
fn reads_modifiers() {
	let event = keys::event(29, 0, 0x1001, true, 3).unwrap();
	let expected = Modifiers {
		shift: true,
		ctrl: true,
		..Modifiers::default()
	};

	assert_eq!(event.modifiers, expected);
	assert!(event.repeat && event.down);
}
