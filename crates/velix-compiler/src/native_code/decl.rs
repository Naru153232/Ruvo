//! 同じファイルに書いた構造体と列挙型を読み、TS の型にする。
//!
//! 対象は、Swift の `struct` と `enum X: String`、Kotlin の `data class` と `enum class`、
//! Java の `record` と `enum`、C++ の `struct` と `enum class`。読めない形は対象にせず、
//! 使った場所が今までどおりの型になる。

use super::NativeLanguage;
use super::parse::{balanced, is_identifier, is_word, mask};
use super::types;

/// 構造体の項目一つ。
#[derive(Clone, Debug)]
pub struct NativeField {
	pub name: String,
	/// TS の型。
	pub ts: String,
}

/// TS に型として見せる宣言。
#[derive(Clone, Debug)]
pub enum NativeShape {
	/// 項目を持つ構造体。
	Record(Vec<NativeField>),
	/// 名前だけを並べた列挙型。
	Choice(Vec<String>),
}

/// 型の名前と中身。
#[derive(Clone, Debug)]
pub struct NativeType {
	pub name: String,
	pub shape: NativeShape,
}

/// 宣言の見つかった場所。
struct Found {
	name: String,
	/// 構造体か。偽なら列挙型。
	record: bool,
	/// 中身。丸括弧か波括弧の内側。
	body: String,
}

impl NativeType {
	/// TS の宣言。
	pub(super) fn declaration(&self) -> String {
		match &self.shape {
			NativeShape::Record(fields) => {
				let lines: String = fields
					.iter()
					.map(|field| {
						// 値がなくてよい項目は、書かなくてもよい。
						let mark = if field.ts.ends_with("| null") {
							"?"
						} else {
							""
						};

						format!("\t{}{mark}: {};\n", field.name, field.ts)
					})
					.collect();

				format!("export interface {} {{\n{lines}}}\n", self.name)
			}
			NativeShape::Choice(names) => {
				let list: Vec<String> = names.iter().map(|name| format!("\"{name}\"")).collect();

				format!("export type {} = {};\n", self.name, list.join(" | "))
			}
		}
	}
}

/// `keyword` の後の名前と、`open` から始まる括弧の中を読む。
fn find(text: &str, keyword: &str, open: u8, record: bool, found: &mut Vec<Found>) {
	let close = if open == b'(' { b')' } else { b'}' };

	for (offset, _) in text.match_indices(keyword) {
		if offset > 0 && is_word(text.as_bytes()[offset - 1]) {
			continue;
		}

		let after = &text[offset + keyword.len()..];
		let after = after.trim_start();
		let end = after
			.find(|letter: char| !(letter.is_alphanumeric() || letter == '_'))
			.unwrap_or(after.len());
		let (name, rest) = after.split_at(end);

		// `enum class` を、Java の `enum` として読まない。
		if !is_identifier(name) || name == "class" || name == "struct" {
			continue;
		}

		let Some(start) = rest.find(open as char) else {
			continue;
		};
		let between = &rest[..start];

		// 型引数のある型と、宣言でない場所は読まない。
		if between.contains(['<', ';', '=', '}', ')']) {
			continue;
		}

		let length = balanced(&rest.as_bytes()[start..], open, close);

		if length < 2 {
			continue;
		}

		found.push(Found {
			name: name.to_owned(),
			record,
			body: rest[start + 1..start + length - 1].to_owned(),
		});
	}
}

/// 波括弧と丸括弧の中を除いた、行と `;` ごとの文。
fn statements(body: &str) -> Vec<String> {
	let mut found = vec![String::new()];
	let mut depth = 0usize;

	for letter in body.chars() {
		match letter {
			'{' => {
				depth += 1;

				// 中身を持つ文は、後で除けるように印を残す。
				if let Some(last) = found.last_mut() {
					last.push('{');
				}
			}
			'}' => depth = depth.saturating_sub(1),
			'\n' | ';' if depth == 0 => found.push(String::new()),
			_ if depth == 0 => {
				if let Some(last) = found.last_mut() {
					last.push(letter);
				}
			}
			_ => {}
		}
	}

	found
}

/// 修飾子を除く。
fn strip<'a>(mut text: &'a str, words: &[&str]) -> &'a str {
	loop {
		text = text.trim_start();

		let Some(rest) = words.iter().find_map(|word| {
			text.strip_prefix(word)
				.filter(|rest| rest.starts_with(char::is_whitespace))
		}) else {
			return text;
		};

		text = rest;
	}
}

/// `= 既定値` を除く。
fn without_default(text: &str) -> &str {
	types::split(text, '=')
		.first()
		.copied()
		.unwrap_or_default()
		.trim()
}

/// 項目の名前と、ソースに書かれた型を並べる。一つでも読めなければ None。
fn fields(language: NativeLanguage, body: &str) -> Option<Vec<(String, String)>> {
	const MODIFIERS: &[&str] = &["public", "internal", "final", "override", "mutable"];
	let items: Vec<String> = match language {
		NativeLanguage::Swift | NativeLanguage::Cpp => statements(body),
		_ => types::split(body, ',')
			.into_iter()
			.map(str::to_owned)
			.collect(),
	};
	let mut found = Vec::new();

	for item in &items {
		let item = strip(item.trim(), MODIFIERS);

		if item.is_empty() {
			continue;
		}

		let (name, kind) = match language {
			NativeLanguage::Swift => {
				let Some(rest) = item
					.strip_prefix("let ")
					.or_else(|| item.strip_prefix("var "))
				else {
					continue;
				};

				// 値を計算するだけの項目は、受け渡さない。
				if rest.contains('{') {
					continue;
				}

				let (name, kind) = rest.split_once(':')?;

				(name, without_default(kind))
			}
			NativeLanguage::Kotlin => {
				let rest = item
					.strip_prefix("val ")
					.or_else(|| item.strip_prefix("var "))?;
				let (name, kind) = rest.split_once(':')?;

				(name, without_default(kind))
			}
			NativeLanguage::Java => {
				let (kind, name) = item.rsplit_once(char::is_whitespace)?;

				(name, kind)
			}
			NativeLanguage::Cpp => {
				// 関数と型の宣言は項目ではない。
				if item.contains(['(', '{']) || item.starts_with("static ") {
					continue;
				}

				let item = without_default(item);

				if item.ends_with(':') {
					continue;
				}

				let (kind, name) = item.rsplit_once(char::is_whitespace)?;

				(name, kind)
			}
		};
		let name = name.trim().trim_matches('`');

		if !is_identifier(name) {
			return None;
		}

		found.push((name.to_owned(), kind.trim().to_owned()));
	}

	(!found.is_empty()).then_some(found)
}

/// 列挙型の名前を並べる。値を持つ形は None。
fn choices(language: NativeLanguage, body: &str) -> Option<Vec<String>> {
	let mut found = Vec::new();
	let items: Vec<String> = if language == NativeLanguage::Swift {
		statements(body)
			.iter()
			.filter_map(|line| line.trim().strip_prefix("case "))
			.flat_map(|line| types::split(line, ','))
			.map(str::to_owned)
			.collect()
	} else {
		// Java と Kotlin は、`;` の後に関数などを書ける。
		let head = body.split(';').next().unwrap_or_default();

		types::split(head, ',')
			.into_iter()
			.map(str::to_owned)
			.collect()
	};

	for item in &items {
		let name = without_default(item).trim_matches('`');

		if name.is_empty() {
			continue;
		}

		if !is_identifier(name) {
			return None;
		}

		found.push(name.to_owned());
	}

	(!found.is_empty()).then_some(found)
}

/// ファイルの中の宣言をすべて読む。
pub(super) fn read(language: NativeLanguage, source: &str) -> Vec<NativeType> {
	let text = mask(language, source);
	let mut found = Vec::new();

	match language {
		NativeLanguage::Swift => {
			find(&text, "struct ", b'{', true, &mut found);
			find(&text, "enum ", b'{', false, &mut found);
			// 値が文字列でない列挙型は、JSON の形が名前と違う。
			found.retain(|item| {
				item.record
					|| text.match_indices("enum ").any(|(offset, _)| {
						let rest = text[offset + 5..].trim_start();

						rest.strip_prefix(item.name.as_str()).is_some_and(|rest| {
							let head = rest.split('{').next().unwrap_or_default();

							head.trim_start().starts_with(':') && head.contains("String")
						})
					})
			});
		}
		NativeLanguage::Kotlin => {
			find(&text, "data class ", b'(', true, &mut found);
			find(&text, "enum class ", b'{', false, &mut found);
		}
		NativeLanguage::Java => {
			find(&text, "record ", b'(', true, &mut found);
			find(&text, "enum ", b'{', false, &mut found);
		}
		NativeLanguage::Cpp => {
			find(&text, "struct ", b'{', true, &mut found);
			find(&text, "enum class ", b'{', false, &mut found);
		}
	}

	let known: Vec<String> = found.iter().map(|item| item.name.clone()).collect();

	found
		.into_iter()
		.filter_map(|item| {
			let shape = if item.record {
				let fields = fields(language, &item.body)?
					.into_iter()
					.map(|(name, kind)| {
						let ts = match language {
							NativeLanguage::Swift => types::swift(&kind, &known),
							NativeLanguage::Cpp => types::cpp(&kind, &known),
							_ => types::jvm(&kind, &known),
						};

						ts.ok().map(|ts| NativeField { name, ts })
					})
					.collect::<Option<Vec<_>>>()?;

				NativeShape::Record(fields)
			} else {
				NativeShape::Choice(choices(language, &item.body)?)
			};

			Some(NativeType {
				name: item.name,
				shape,
			})
		})
		.collect()
}
