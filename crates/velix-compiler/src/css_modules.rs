//! `*.module.css` のクラス名をファイルごとの別名にする。
//!
//! 値の表記を変えないよう CSS は印字し直さず、セレクターの `.name` だけを書き換える。
//! `{` で終わる部分をセレクターとみなし、コメントと文字列は飛ばす。

use crate::module::{quote, to_function_body};

/// CSS Modules として扱う id かどうか。
pub(crate) fn is_css_module(id: &str) -> bool {
	id.ends_with(".module.css")
}

/// 書き換えた CSS と、クラス名の対応表を公開するモジュールのコードを返す。
pub(crate) fn scope(id: &str, css: &str) -> (String, String) {
	let suffix = format!("_{:08x}", hash(id));
	let mut names: Vec<&str> = Vec::new();
	let mut scoped = String::with_capacity(css.len());
	let mut copied = 0;
	for class in classes(css) {
		let name = &css[class.0..class.1];
		if !names.contains(&name) {
			names.push(name);
		}
		scoped.push_str(&css[copied..class.1]);
		scoped.push_str(&suffix);
		copied = class.1;
	}
	scoped.push_str(&css[copied..]);

	let entries: Vec<String> = (names.iter())
		.map(|name| format!("{}: {}", quote(name), quote(&format!("{name}{suffix}"))))
		.collect();
	let source = format!("export default {{ {} }};", entries.join(", "));
	(scoped, to_function_body(&source))
}

/// セレクターにあるクラス名の `(開始, 終了)`。
fn classes(css: &str) -> Vec<(usize, usize)> {
	let bytes = css.as_bytes();
	let mut found = Vec::new();
	// 今の区切りで見つけた候補。`{` で終われば確定する。
	let mut pending = Vec::new();
	let mut at_rule = None;
	let mut i = 0;
	while i < bytes.len() {
		match bytes[i] {
			b'/' if bytes.get(i + 1) == Some(&b'*') => {
				i = css[i + 2..]
					.find("*/")
					.map_or(bytes.len(), |end| i + 4 + end);
				continue;
			}
			quote @ (b'"' | b'\'') => {
				i = string_end(bytes, i, quote);
				at_rule.get_or_insert(false);
				continue;
			}
			b'{' => {
				if at_rule != Some(true) {
					found.append(&mut pending);
				}
				(at_rule, _) = (None, pending.clear());
			}
			b';' | b'}' => (at_rule, _) = (None, pending.clear()),
			byte if !byte.is_ascii_whitespace() => {
				at_rule.get_or_insert(byte == b'@');
				if byte == b'.' && bytes.get(i + 1).is_some_and(|&b| starts_name(b)) {
					let end = (i + 1..bytes.len())
						.find(|&j| !continues_name(bytes[j]))
						.unwrap_or(bytes.len());
					pending.push((i + 1, end));
					i = end;
					continue;
				}
			}
			_ => {}
		}
		i += 1;
	}
	found
}

/// 引用符で始まる文字列の次の位置。
fn string_end(bytes: &[u8], start: usize, quote: u8) -> usize {
	let mut i = start + 1;
	while i < bytes.len() && bytes[i] != quote {
		i += if bytes[i] == b'\\' { 2 } else { 1 };
	}
	i + 1
}

/// クラス名の先頭になれるバイト。数字で始まる `.5` は数値。
fn starts_name(byte: u8) -> bool {
	byte.is_ascii_alphabetic() || matches!(byte, b'_' | b'-') || !byte.is_ascii()
}

/// クラス名の続きになれるバイト。
fn continues_name(byte: u8) -> bool {
	starts_name(byte) || byte.is_ascii_digit()
}

/// id ごとに決まる短い値(FNV-1a)。実行のたびに同じになる。
fn hash(id: &str) -> u32 {
	id.bytes().fold(0x811c_9dc5, |hash, byte| {
		(hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
	})
}
