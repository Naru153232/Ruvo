//! InputConnection の操作が、入力欄を正しく変えることを確認する。

use std::ops::Range;

use velix_shell_android::text::{ImeSession, TextEditor, TextState};

/// Engine の約束どおりに動く入力欄。位置は UTF-16 で数える。
#[derive(Default)]
struct Field {
	text: Vec<u16>,
	selection: Range<usize>,
	composing: Option<Range<usize>>,
}

impl Field {
	/// 文字と、キャレットの位置から作る。
	fn new(text: &str, caret: usize) -> Self {
		Self {
			text: text.encode_utf16().collect(),
			selection: caret..caret,
			composing: None,
		}
	}

	/// 今の文字を返す。
	fn text(&self) -> String {
		String::from_utf16(&self.text).expect("文字の途中で切れていない")
	}
}

impl TextEditor for Field {
	/// 今の状態を返す。
	fn state(&self) -> Option<TextState> {
		Some(TextState {
			text: self.text(),
			selection: self.selection.clone(),
			composing: self.composing.clone(),
		})
	}

	/// 範囲、変換中の範囲、選択範囲の順に対象を選んで置き換える。
	fn replace_text(&mut self, range: Option<Range<usize>>, text: &str) {
		let range = range
			.or(self.composing.take())
			.unwrap_or(self.selection.clone());
		let text: Vec<u16> = text.encode_utf16().collect();
		let end = range.start + text.len();

		self.text.splice(range, text);
		self.selection = end..end;
		self.composing = None;
	}

	/// 変換中の文字を置き換える。
	fn set_composing(&mut self, text: &str, selection: Range<usize>) {
		let start = self.composing.as_ref().unwrap_or(&self.selection).start;

		self.replace_text(None, text);
		let end = self.selection.end;

		self.composing = (end > start).then_some(start..end);
		self.selection = start + selection.start..start + selection.end;
	}

	/// 変換を確定する。
	fn finish_composing(&mut self) {
		self.composing = None;
	}

	/// 選択範囲を変える。
	fn set_selection(&mut self, range: Range<usize>) {
		self.selection = range;
	}
}

/// 日本語の変換と確定。変換中は範囲が IME に返る。
#[test]
fn composes_and_commits() {
	let (mut ime, mut field) = (ImeSession::default(), Field::new("あ", 1));

	ime.compose(&mut field, "にほん", 1);
	assert_eq!(ime.report(&field), [4, 4, 1, 4]);
	ime.commit(&mut field, "日本", 1);
	assert_eq!(field.text(), "あ日本");
	assert_eq!(ime.report(&field), [3, 3, -1, -1]);
}

/// 確定済みの語を変換中に戻してから、別の語に置き換える。
#[test]
fn recomposes_an_existing_word() {
	let (mut ime, mut field) = (ImeSession::default(), Field::new("teh cat", 3));

	ime.set_region(&field, 0, 3);
	assert_eq!(field.text(), "teh cat");
	assert_eq!(ime.report(&field), [3, 3, 0, 3]);
	ime.commit(&mut field, "the", 1);
	assert_eq!(field.text(), "the cat");
	assert_eq!(ime.report(&field), [3, 3, -1, -1]);
}

/// 戻した範囲は、確定すると残らない。
#[test]
fn finishing_forgets_the_region() {
	let (mut ime, mut field) = (ImeSession::default(), Field::new("abc", 3));

	ime.set_region(&field, 0, 3);
	ime.finish(&mut field);
	ime.commit(&mut field, "d", 1);
	assert_eq!(field.text(), "abcd");
}

/// newCursorPosition は、正なら入れた文字の末尾、0以下なら先頭から数える。
#[test]
fn places_the_cursor() {
	let (mut ime, mut field) = (ImeSession::default(), Field::new("ab", 1));

	ime.commit(&mut field, "()", 0);
	assert_eq!(field.selection, 1..1);
	ime.commit(&mut field, "x", 2);
	assert_eq!(
		(field.text().as_str(), field.selection.clone()),
		("ax()b", 3..3)
	);
	ime.commit(&mut field, "y", -100);
	assert_eq!(field.selection, 0..0);
	ime.commit(&mut field, "z", i32::MAX);
	assert_eq!(field.selection, 7..7);
}

/// 選択範囲を残し、その前後だけを消す。
#[test]
fn deletes_around_the_selection() {
	let (mut ime, mut field) = (ImeSession::default(), Field::new("abcdef", 0));

	field.selection = 2..4;
	ime.delete_surrounding(&mut field, 1, 1, false);
	assert_eq!(
		(field.text().as_str(), field.selection.clone()),
		("acdf", 1..3)
	);
	ime.delete_surrounding(&mut field, 99, 99, false);
	assert_eq!(field.text(), "cd");
}

/// 絵文字の途中で切らない。コードポイント単位の指定にも従う。
#[test]
fn keeps_surrogate_pairs() {
	let (mut ime, mut field) = (ImeSession::default(), Field::new("a😀b", 3));

	ime.delete_surrounding(&mut field, 1, 0, false);
	assert_eq!(field.text(), "ab");
	let mut field = Field::new("a😀😀b", 5);

	ime.delete_surrounding(&mut field, 2, 0, true);
	assert_eq!(field.text(), "ab");
}

/// 文書の外や逆向きの範囲を渡されても、範囲内に直す。
#[test]
fn clamps_ranges() {
	let (mut ime, mut field) = (ImeSession::default(), Field::new("a😀", 0));

	ime.select(&mut field, 9, -3);
	assert_eq!(field.selection, 0..3);
	ime.select(&mut field, 2, 2);
	assert_eq!(field.selection, 1..1);
	ime.set_region(&field, 1, 1);
	assert_eq!(ime.report(&field)[2..], [-1, -1]);
}
