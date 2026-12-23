//! 物理キーの名前と、押されているキーの管理を確認する。

use velix_platform::Modifiers;
use velix_shell_macos::keyboard::Keyboard;
use velix_shell_macos::keys::{code, key};

const NONE: Modifiers = Modifiers {
	shift: false,
	ctrl: false,
	alt: false,
	meta: false,
};
const SHIFT: Modifiers = Modifiers {
	shift: true,
	..NONE
};
const META: Modifiers = Modifiers { meta: true, ..NONE };

/// 代表的なキーが、DOM の code と同じ名前になる。
#[test]
fn maps_codes() {
	let expected = [
		(0, "KeyA"),
		(6, "KeyZ"),
		(18, "Digit1"),
		(29, "Digit0"),
		(36, "Enter"),
		(51, "Backspace"),
		(53, "Escape"),
		(82, "Numpad0"),
		(92, "Numpad9"),
		(93, "IntlYen"),
		(94, "IntlRo"),
		(102, "Lang2"),
		(104, "Lang1"),
		(122, "F1"),
		(90, "F20"),
		(123, "ArrowLeft"),
		(126, "ArrowUp"),
		(52, ""),
		(500, ""),
	];

	for (keycode, name) in expected {
		assert_eq!(code(keycode), name, "{keycode}");
	}
}

/// 文字のキーは入力される文字、それ以外は DOM の名前になる。
#[test]
fn maps_keys() {
	assert_eq!(key(0, "A"), "A");
	assert_eq!(key(49, " "), " ");
	assert_eq!(key(76, "\u{3}"), "Enter");
	assert_eq!(key(48, "\u{19}"), "Tab");
	assert_eq!(key(51, "\u{7f}"), "Backspace");
	assert_eq!(key(123, "\u{f702}"), "ArrowLeft");
	assert_eq!(key(122, "\u{f704}"), "F1");
	assert_eq!(key(60, ""), "Shift");
	assert_eq!(key(55, ""), "Meta");
	assert_eq!(key(83, "1"), "1");
	assert_eq!(key(102, ""), "Eisu");
	assert_eq!(key(14, ""), "Dead");
	assert_eq!(key(500, ""), "Unidentified");
}

/// 離したときは、押したときと同じ名前を返す。先に Shift を離しても変わらない。
#[test]
fn releases_with_the_same_key() {
	let mut keyboard = Keyboard::default();
	let down = keyboard.press(0, "A", false, SHIFT);

	assert_eq!((down.down, &*down.key, &*down.code), (true, "A", "KeyA"));
	let up = keyboard.release(0, NONE).unwrap();

	assert_eq!((up.down, &*up.key, up.modifiers), (false, "A", NONE));
}

/// 押したことを伝えていないキーは、離したことも伝えない。変換中のキーがこれにあたる。
#[test]
fn ignores_a_release_without_a_press() {
	assert_eq!(Keyboard::default().release(0, NONE), None);
}

/// 押し続けても、離すのは1回になる。
#[test]
fn repeats_are_released_once() {
	let mut keyboard = Keyboard::default();

	keyboard.press(0, "a", false, NONE);
	assert!(keyboard.press(0, "a", true, NONE).repeat);
	assert!(keyboard.release(0, NONE).is_some());
	assert_eq!(keyboard.release(0, NONE), None);
}

/// 左右の Shift を重ねて押しても、それぞれの押下と解放を区別する。
#[test]
fn tracks_both_shift_keys() {
	let mut keyboard = Keyboard::default();
	let mut change = |keycode, modifiers| -> Vec<(String, bool)> {
		let events = keyboard.change_modifier(keycode, modifiers);

		events
			.into_iter()
			.map(|event| (event.code, event.down))
			.collect()
	};

	assert_eq!(change(56, SHIFT), [("ShiftLeft".into(), true)]);
	assert_eq!(change(60, SHIFT), [("ShiftRight".into(), true)]);
	assert_eq!(change(56, SHIFT), [("ShiftLeft".into(), false)]);
	assert_eq!(change(60, NONE), [("ShiftRight".into(), false)]);
}

/// Command を押している間に離したキーは AppKit から届かないので、Command と一緒に離す。
#[test]
fn command_releases_the_other_keys() {
	let mut keyboard = Keyboard::default();

	keyboard.change_modifier(55, META);
	keyboard.press(8, "c", false, META);
	let events = keyboard.change_modifier(55, NONE);
	let codes: Vec<_> = events
		.iter()
		.map(|event| (&*event.code, event.down))
		.collect();

	assert_eq!(codes, [("KeyC", false), ("MetaLeft", false)]);
}

/// Caps Lock は切り替えのたびに1回しか届かないので、押してすぐ離したことにする。
#[test]
fn caps_lock_is_pressed_and_released() {
	let mut keyboard = Keyboard::default();

	for _ in 0..2 {
		let events = keyboard.change_modifier(57, NONE);
		let downs: Vec<_> = events.iter().map(|event| event.down).collect();

		assert_eq!(downs, [true, false]);
	}
}

/// ウィンドウが入力を失ったら、押されているキーをすべて離す。
#[test]
fn releases_everything() {
	let mut keyboard = Keyboard::default();

	keyboard.change_modifier(56, SHIFT);
	keyboard.press(0, "A", false, SHIFT);
	let events = keyboard.release_all();

	assert_eq!(events.len(), 2);
	assert!(
		events
			.iter()
			.all(|event| !event.down && event.modifiers == NONE)
	);
	assert!(keyboard.release_all().is_empty());
}
