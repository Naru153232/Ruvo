//! ブラウザ側の登録表を代役にして、計測・描画のフォント番号の寿命を確かめる。

use ruvo_platform::{Paragraph, Span, TextAlign, TextStyle, TextSystem};
use ruvo_shell_web::text;
use text::{BrowserText, FontFile, FontKey, Measure};

#[path = "../src/wasm/fonts.rs"]
mod fonts;

use fonts::FontTable;

/// JS の一覧と同じく、番号を 0 から振り直す。
mod ffi {
	use std::cell::RefCell;

	thread_local! {
		pub static LIST: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
	}

	/// CSS の指定を追加する。
	pub fn font_register(css: &str) -> u32 {
		LIST.with_borrow_mut(|list| {
			list.push(css.into());
			list.len() as u32 - 1
		})
	}

	/// まとめて番号を無効にする。
	pub fn font_reset() {
		LIST.with_borrow_mut(Vec::clear);
	}

	/// 書体の登録は成功するものとする。
	pub fn font_add(_: u32, _: &str, _: &str, _: bool, _: &[u8]) -> bool {
		true
	}

	/// `@font-face` の登録も成功するものとする。
	pub fn font_face(_: u32, _: &str, _: &str, _: bool, _: &str, _: &str, _: &[u8]) -> bool {
		true
	}

	/// 書体の実体は持たない。
	pub fn font_release(_: u32) {}

	/// 有効な番号で高さを尋ねたことを確かめる。
	pub fn font_metrics(id: u32) -> (f32, f32) {
		LIST.with_borrow(|list| assert!((id as usize) < list.len()));
		(12., 4.)
	}

	/// 有効な番号で幅を尋ねたことを確かめる。
	pub fn font_width(id: u32, _: f32, _: &str) -> f32 {
		LIST.with_borrow(|list| assert!((id as usize) < list.len()));
		12.
	}
}

/// 小数のサイズが増え続けても古い番号を手放し、代替書体を残して再登録できる。
#[test]
fn bounds_font_ids_and_registers_again_after_trim() {
	let table = FontTable::default();
	let mut browser = BrowserText::new(table.clone());
	let file = FontFile {
		families: vec!["Test".into()],
		weight: "400".into(),
		italic: false,
	};

	table.add_font(&file, &[]).unwrap();

	let mut paragraph = Paragraph {
		spans: vec![Span {
			text: "hello".into(),
			style: TextStyle {
				size: 16.,
				..TextStyle::default()
			},
		}],
		align: TextAlign::Start,
		rtl: false,
		wrap: true,
		ellipsis: false,
		max_lines: None,
		tabs: ruvo_platform::Tabs::default(),
		boxes: Vec::new(),
	};
	let first = FontKey::new(&paragraph.spans[0].style);

	for i in 0..20_500 {
		paragraph.spans[0].style.size = 16. + i as f32 * 0.0001;
		browser.layout(&paragraph, None);
		ffi::LIST.with_borrow(|list| assert!(list.len() <= FontTable::MAX_IDS));
	}

	let before = table.id(&first);
	let css = ffi::LIST.with_borrow(|list| list[before as usize].clone());

	assert!(css.starts_with(&first.to_css()));
	assert!(css.contains("Test"));
	browser.trim();
	ffi::LIST.with_borrow(|list| assert!(list.is_empty()));
	assert_eq!(table.id(&first), 0);
	ffi::LIST.with_borrow(|list| assert_eq!(list, &[css]));
}
