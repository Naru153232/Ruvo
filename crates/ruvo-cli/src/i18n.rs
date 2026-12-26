//! CLI の表示を利用者の言語にする。
//!
//! 主な機能
//! - 原文は英語のまま書き、出力する直前に訳の表(`locales/<言語>.tsv`)と照合して置き換える
//! - 言語は `language` モジュールが決める。訳の表がない言語は原文の英語で出す

use std::sync::OnceLock;

use crate::language::{self, COUNT};

/// 原文を固定の部分に分けたものと、その訳。
struct Entry {
	parts: Vec<String>,
	translation: Vec<String>,
}

/// 今の言語で使う訳の表。英語のまま出すなら `None`。
fn catalog() -> Option<&'static [Entry]> {
	static CATALOGS: [OnceLock<Vec<Entry>>; COUNT] = [const { OnceLock::new() }; COUNT];

	let language = language::current();

	if language.messages.is_empty() {
		return None;
	}

	Some(CATALOGS[language.index()].get_or_init(|| parse(language.messages)))
}

/// 表を読む。固定の部分が長い、より具体的な原文から照合する。
fn parse(table: &str) -> Vec<Entry> {
	let mut entries: Vec<Entry> = table
		.lines()
		.filter(|line| !line.starts_with('#'))
		.filter_map(|line| line.split_once('\t'))
		.map(|(source, translation)| Entry {
			parts: split(source),
			translation: split(translation),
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

/// 全体、行、`: ` で区切った部分の順に訳を探す。見つからない部分はそのまま残す。
fn translate(entries: &[Entry], text: &str, depth: u8) -> String {
	if depth > 6 || text.is_empty() {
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
		let entries = parse("Error: {error:#}\tエラー: {}\n{} does not exist\t{} がありません\n");

		assert_eq!(
			translate(&entries, "Error: app does not exist", 0),
			"エラー: app がありません"
		);
	}

	/// 警告のプロパティ名も、その下のソース行や候補も失わない。
	#[test]
	fn property_diagnostic_keeps_details() {
		let details = "backgroud-color\n    backgroud-color: red;\n  background-color";

		for language in &language::LANGUAGES[1..] {
			let entries = parse(language.messages);
			let message = translate(&entries, &format!("Unsupported property: {details}"), 0);

			assert!(message.contains(details), "{}: {message}", language.code);
		}
	}

	/// 訳の表の各行は、原文と訳で値の数が同じ。どの言語も同じ原文を持つ。
	#[test]
	fn catalog_placeholders_match() {
		let sources = |table: &'static str| {
			let mut sources: Vec<&str> = table
				.lines()
				.filter(|line| !line.starts_with('#'))
				.map(|line| {
					let (source, translation) = line.split_once('\t').expect(line);

					assert_eq!(split(source).len(), split(translation).len(), "{line}");
					source
				})
				.collect();

			sources.sort_unstable();
			sources
		};
		let japanese = sources(language::LANGUAGES[1].messages);

		for language in &language::LANGUAGES[1..] {
			assert_eq!(sources(language.messages), japanese, "{}", language.code);
		}
	}
}
