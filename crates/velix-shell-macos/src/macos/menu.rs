//! 画面上部のメニュー。
//!
//! 主な機能
//! - 終了、非表示、しまう、閉じる
//! - 取り消す、やり直す、切り取り、コピー、ペースト、すべてを選択
//!
//! 編集の項目は、入力を受けているビューの同名のメソッドを呼ぶ。

use objc2::rc::Retained;
use objc2::runtime::Sel;
use objc2::{MainThreadMarker, MainThreadOnly, sel};
use objc2_app_kit::{NSApplication, NSMenu, NSMenuItem};
use objc2_foundation::NSString;

/// 項目の名前、呼び出すメソッド、Command と組み合わせるキー。
type Item<'a> = (&'a str, Sel, &'a str);

/// メニューを作って表示する。`name` は利用者に見せるアプリの名前。
pub fn install(mtm: MainThreadMarker, name: &str) {
	let bar = NSMenu::new(mtm);
	let (hide, quit) = (format!("{name} を隠す"), format!("{name} を終了"));
	let app: [Item; 2] = [(&hide, sel!(hide:), "h"), (&quit, sel!(terminate:), "q")];
	let edit: [Item; 6] = [
		("取り消す", sel!(undo:), "z"),
		// 大文字のキーは、Shift も一緒に押すことを表す。
		("やり直す", sel!(redo:), "Z"),
		("切り取り", sel!(cut:), "x"),
		("コピー", sel!(copy:), "c"),
		("ペースト", sel!(paste:), "v"),
		("すべてを選択", sel!(selectAll:), "a"),
	];
	let window: [Item; 2] = [
		("しまう", sel!(performMiniaturize:), "m"),
		("閉じる", sel!(performClose:), "w"),
	];

	add(&bar, name, &app, mtm);
	add(&bar, "編集", &edit, mtm);
	let window = add(&bar, "ウインドウ", &window, mtm);
	let app = NSApplication::sharedApplication(mtm);

	app.setMainMenu(Some(&bar));
	app.setWindowsMenu(Some(&window));
}

/// 1つのメニューを加える。
fn add(bar: &NSMenu, title: &str, items: &[Item], mtm: MainThreadMarker) -> Retained<NSMenu> {
	let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str(title));

	for (title, action, key) in items {
		let (title, key) = (NSString::from_str(title), NSString::from_str(key));

		// SAFETY: どのメソッドも送り手を1つ受け取る形で、存在しなければ項目が無効になる。
		unsafe { menu.addItemWithTitle_action_keyEquivalent(&title, Some(*action), &key) };
	}

	let holder = NSMenuItem::new(mtm);

	holder.setSubmenu(Some(&menu));
	bar.addItem(&holder);
	menu
}
