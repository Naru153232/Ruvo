//! 物理キーボードのキーを、Web と同じ名前へ直す。
//!
//! 主な機能
//! - USB HID のキー番号から `KeyboardEvent.code` への変換
//! - 文字を入力しないキーの `KeyboardEvent.key` への変換

/// 連続した番号に並ぶ記号と操作キーの code。先頭は 0x28 (Enter)。
const CONTROLS: [&str; 18] = [
	"Enter",
	"Escape",
	"Backspace",
	"Tab",
	"Space",
	"Minus",
	"Equal",
	"BracketLeft",
	"BracketRight",
	"Backslash",
	"Backslash",
	"Semicolon",
	"Quote",
	"Backquote",
	"Comma",
	"Period",
	"Slash",
	"CapsLock",
];

/// 連続した番号に並ぶ移動キーの code。先頭は 0x49 (Insert)。
const NAVIGATION: [&str; 10] = [
	"Insert",
	"Home",
	"PageUp",
	"Delete",
	"End",
	"PageDown",
	"ArrowRight",
	"ArrowLeft",
	"ArrowDown",
	"ArrowUp",
];

/// 連続した番号に並ぶ修飾キーの code。先頭は 0xE0 (左 Control)。
const MODIFIERS: [&str; 8] = [
	"ControlLeft",
	"ShiftLeft",
	"AltLeft",
	"MetaLeft",
	"ControlRight",
	"ShiftRight",
	"AltRight",
	"MetaRight",
];

/// HID のキー番号を `KeyboardEvent.code` に直す。対応しないキーは空文字列。
pub fn code(usage: u16) -> String {
	let at = |table: &[&str], first: u16| {
		table
			.get(usize::from(usage - first))
			.copied()
			.unwrap_or_default()
			.to_owned()
	};

	match usage {
		0x04..=0x1D => format!("Key{}", char::from(b'A' + (usage - 0x04) as u8)),
		// 番号は 1 から 9、最後に 0 の順に並ぶ。
		0x1E..=0x27 => format!("Digit{}", (usage - 0x1D) % 10),
		0x28..=0x39 => at(&CONTROLS, 0x28),
		0x3A..=0x45 => format!("F{}", usage - 0x39),
		0x49..=0x52 => at(&NAVIGATION, 0x49),
		0x87 => "IntlRo".into(),
		0x89 => "IntlYen".into(),
		0x90 => "Lang1".into(),
		0x91 => "Lang2".into(),
		0xE0..=0xE7 => at(&MODIFIERS, 0xE0),
		_ => String::new(),
	}
}

/// `KeyboardEvent.key` を作る。
///
/// iOS は矢印などの文字に `UIKeyInputLeftArrow` のような内部の名前を返すので、
/// 文字を入力しないキーは番号から決める。
pub fn key(usage: u16, characters: &str) -> String {
	match usage {
		0x28..=0x2B | 0x39 | 0x3A..=0x45 | 0x49..=0x52 => code(usage),
		0x2C => " ".into(),
		0xE0..=0xE7 => code(usage)
			.trim_end_matches("Left")
			.trim_end_matches("Right")
			.to_owned(),
		_ if characters.is_empty() => "Unidentified".into(),
		_ => characters.to_owned(),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// 表の先頭と末尾が正しいキーに対応する。
	#[test]
	fn maps_codes() {
		let expected = [
			(0x04, "KeyA"),
			(0x1D, "KeyZ"),
			(0x1E, "Digit1"),
			(0x27, "Digit0"),
			(0x28, "Enter"),
			(0x39, "CapsLock"),
			(0x3A, "F1"),
			(0x45, "F12"),
			(0x49, "Insert"),
			(0x52, "ArrowUp"),
			(0xE0, "ControlLeft"),
			(0xE7, "MetaRight"),
			(0xFF, ""),
		];

		for (usage, name) in expected {
			assert_eq!(code(usage), name);
		}
	}

	/// 文字のキーは入力される文字、それ以外は名前になる。
	#[test]
	fn maps_keys() {
		assert_eq!(key(0x04, "A"), "A");
		assert_eq!(key(0x50, "UIKeyInputLeftArrow"), "ArrowLeft");
		assert_eq!(key(0x2C, " "), " ");
		assert_eq!(key(0xE1, ""), "Shift");
		assert_eq!(key(0xE4, ""), "Control");
		assert_eq!(key(0xFF, ""), "Unidentified");
	}
}
