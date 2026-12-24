//! CLI の表示を利用者の言語にする。
//!
//! 主な機能
//! - 原文は日本語のまま書き、出力する直前に訳の表(`locales/<言語>.tsv`)と照合して置き換える
//! - 言語は `VELIX_LANG`、`LC_ALL`、`LC_MESSAGES`、`LANG` の順に調べる。分からなければ日本語
//! - 訳のない言語は英語にする

use std::sync::OnceLock;

/// 言語を足すときは、`locales` に表を置いてここに 1 行足す。
const CATALOGS: &[(&str, &str)] = &[("en", include_str!("../locales/en.tsv"))];

/// 原文を固定の部分に分けたものと、その訳。
struct Entry {
	parts: Vec<String>,
	translation: Vec<String>,
}

/// このプロセスで使う訳の表。日本語のまま出すなら `None`。
fn catalog() -> Option<&'static [Entry]> {
	static CATALOG: OnceLock<Option<Vec<Entry>>> = OnceLock::new();

	CATALOG
		.get_or_init(|| {
			let language = ["VELIX_LANG", "LC_ALL", "LC_MESSAGES", "LANG"]
				.iter()
				.find_map(|name| std::env::var(name).ok().filter(|value| !value.is_empty()))?;
			let code = language.split(['_', '-', '.', '@']).next()?.to_lowercase();

			if matches!(code.as_str(), "ja" | "c" | "posix") {
				return None;
			}

			let (_, table) = CATALOGS
				.iter()
				.find(|(name, _)| *name == code)
				.unwrap_or(&CATALOGS[0]);

			Some(parse(table))
		})
		.as_deref()
}

/// 表を読む。固定の部分が長い、より具体的な原文から照合する。
fn parse(table: &str) -> Vec<Entry> {
	let mut entries: Vec<Entry> = table
		.lines()
		.filter(|line| !line.starts_with('#'))
		.filter_map(|line| line.split_once('\t'))
		.map(|(source, translation)| {
			let mut parts = split(source);

			// `…: ` のように後ろに値を足して使う原文は、その値も受け取る。
			if parts.len() == 1 && parts[0].ends_with(": ") {
				parts.push(String::new());
			}

			Entry {
				parts,
				translation: split(translation),
			}
		})
		.collect();

	entries
		.sort_by_key(|entry| std::cmp::Reverse(entry.parts.iter().map(String::len).sum::<usize>()));
	entries
}

/// Rust の書式の文字列を、値が入る場所で区切る。エスケープも戻す。
fn split(text: &str) -> Vec<String> {
	let mut parts = vec![String::new()];
	let mut characters = text.chars().peekable();

	while let Some(character) = characters.next() {
		let character = match character {
			'\\' => match characters.next() {
				Some('n') => '\n',
				Some('t') => '\t',
				Some(other) => other,
				None => break,
			},
			'{' if characters.next_if_eq(&'{').is_some() => '{',
			'}' if characters.next_if_eq(&'}').is_some() => '}',
			'{' => {
				for skipped in characters.by_ref() {
					if skipped == '}' {
						break;
					}
				}

				parts.push(String::new());
				continue;
			}
			other => other,
		};

		if let Some(last) = parts.last_mut() {
			last.push(character);
		}
	}

	parts
}

/// `text` が原文の形なら、値の部分を順に返す。
fn captures<'a>(parts: &[String], text: &'a str) -> Option<Vec<&'a str>> {
	let (first, rest) = parts.split_first()?;
	let mut remaining = text.strip_prefix(first.as_str())?;
	let Some((last, middle)) = rest.split_last() else {
		return remaining.is_empty().then(Vec::new);
	};
	let mut values = Vec::new();

	for part in middle {
		let at = remaining.find(part.as_str())?;

		values.push(&remaining[..at]);
		remaining = &remaining[at + part.len()..];
	}

	values.push(remaining.strip_suffix(last.as_str())?);
	Some(values)
}

/// 日本語を含むかを返す。
fn has_japanese(text: &str) -> bool {
	text.chars()
		.any(|c| matches!(c, '\u{3040}'..='\u{30ff}' | '\u{4e00}'..='\u{9fff}'))
}

/// 全体、行、`: ` で区切った部分の順に訳を探す。見つからない部分はそのまま残す。
fn translate(entries: &[Entry], text: &str, depth: u8) -> String {
	if depth > 6 || !has_japanese(text) {
		return text.to_owned();
	}

	for entry in entries {
		let Some(values) = captures(&entry.parts, text) else {
			continue;
		};
		let mut result = entry.translation[0].clone();

		for (index, part) in entry.translation.iter().enumerate().skip(1) {
			if let Some(value) = values.get(index - 1) {
				result.push_str(&translate(entries, value, depth + 1));
			}

			result.push_str(part);
		}

		return result;
	}

	for separator in ["\n", ": "] {
		if let Some((head, tail)) = text.split_once(separator) {
			let head = translate(entries, head, depth + 1);
			let tail = translate(entries, tail, depth + 1);

			return format!("{head}{separator}{tail}");
		}
	}

	// 「ファイル:行:列 説明」のように、前に場所が付いた文。
	for (at, _) in text.match_indices(' ') {
		let (head, tail) = text.split_at(at + 1);

		if entries
			.iter()
			.any(|entry| captures(&entry.parts, tail).is_some())
		{
			return format!("{head}{}", translate(entries, tail, depth + 1));
		}
	}

	text.to_owned()
}

/// 利用者の言語にした文を返す。`[` で始まるのはアプリが出した記録なので変えない。
pub fn tr(text: &str) -> String {
	match catalog() {
		Some(entries) if !text.starts_with('[') => translate(entries, text, 0),
		_ => text.to_owned(),
	}
}

/// コマンドのヘルプを利用者の言語にする。
pub fn localize(command: clap::Command) -> clap::Command {
	let about = command.get_about().map(|about| tr(&about.to_string()));
	let command = match about {
		Some(about) => command.about(about),
		None => command,
	};

	command
		.mut_args(
			|arg| match arg.get_help().map(|help| tr(&help.to_string())) {
				Some(help) => arg.help(help),
				None => arg,
			},
		)
		.mut_subcommands(localize)
}

/// このクレートの `println!` と `eprintln!` を、訳してから出力するものに置き換える。
macro_rules! println {
	() => {
		::std::println!()
	};
	($($argument:tt)*) => {
		::std::println!("{}", $crate::i18n::tr(&::std::format!($($argument)*)))
	};
}

macro_rules! eprintln {
	() => {
		::std::eprintln!()
	};
	($($argument:tt)*) => {
		::std::eprintln!("{}", $crate::i18n::tr(&::std::format!($($argument)*)))
	};
}

#[cfg(test)]
mod tests {
	use super::*;

	/// 値を引き継ぎ、原因の連なりも訳す。
	#[test]
	fn translate_values_and_causes() {
		let entries = parse("エラー: {error:#}\tError: {}\n{} がありません\t{} does not exist\n");

		assert_eq!(
			translate(&entries, "エラー: app がありません", 0),
			"Error: app does not exist"
		);
	}
}
