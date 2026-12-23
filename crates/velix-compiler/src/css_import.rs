//! CSS の先頭にある `@import` を取り出す。
//!
//! Engine は `@import` を読まないので、compiler が参照先を import 元より先に並べて送り、
//! 文そのものは改行だけを残して消す。

use std::path::Path;

use crate::css_modules::is_css_module;
use crate::resolve::{is_css, resolve};

/// `@import` 文 1 つ。
#[derive(Clone)]
pub(crate) struct CssImport {
	pub specifier: String,
	/// 元のソースでの文の開始位置。
	pub offset: usize,
	/// url の後ろに media などの条件がある。
	pub conditional: bool,
}

/// `importer` の `@import` が指す CSS の id。CSS では `./` のない指定も相対パス。
pub(crate) fn target(root: &Path, importer: &str, import: &CssImport) -> Result<String, String> {
	let specifier = import.specifier.as_str();

	if import.conditional {
		return Err("@import with media, layer or supports conditions is not supported".into());
	}

	if specifier.is_empty() || specifier.contains(':') || specifier.starts_with('/') {
		return Err(format!(
			"cannot @import \"{specifier}\": only local files are supported"
		));
	}

	let relative = if specifier.starts_with('.') {
		specifier.to_string()
	} else {
		format!("./{specifier}")
	};
	let id = resolve(root, importer, &relative)?;

	if !is_css(&id) {
		return Err(format!(
			"cannot @import \"{id}\": only CSS files are supported"
		));
	}

	if is_css_module(&id) {
		return Err(format!(
			"cannot @import the CSS module \"{id}\"; import it from TypeScript"
		));
	}

	Ok(id)
}

/// `source` から `@import` を取り除いた CSS と、取り除いた内容を返す。
pub(crate) fn extract(source: &str) -> (String, Vec<CssImport>) {
	let mut css = String::with_capacity(source.len());
	let mut imports = Vec::new();
	let (mut copied, mut at) = (0, 0);

	loop {
		at = skip_blank(source, at);
		let rest = &source[at..];
		let import = starts_with_word(rest, "@import");
		// `@import` の前に置けるのは `@charset` と `@layer a, b;` だけ。
		let allowed =
			import || starts_with_word(rest, "@charset") || starts_with_word(rest, "@layer");
		let Some((end, block)) = statement_end(rest).filter(|_| allowed) else {
			break;
		};

		if block {
			break;
		}

		if import {
			let (specifier, after) = url(rest["@import".len()..end].trim_end_matches(';').trim());

			imports.push(CssImport {
				specifier,
				offset: at,
				conditional: !after.trim().is_empty(),
			});
			css.push_str(&source[copied..at]);
			css.extend(rest[..end].matches('\n'));
			copied = at + end;
		}

		at += end;
	}

	css.push_str(&source[copied..]);
	(css, imports)
}

/// 大文字小文字を区別せず、`word` で始まるかを調べる。
fn starts_with_word(text: &str, word: &str) -> bool {
	text.get(..word.len())
		.is_some_and(|head| head.eq_ignore_ascii_case(word))
}

/// 空白とコメントを飛ばした位置。
fn skip_blank(source: &str, mut at: usize) -> usize {
	loop {
		let rest = &source[at..];
		let trimmed = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');

		at += rest.len() - trimmed.len();
		let Some(comment) = trimmed.strip_prefix("/*") else {
			return at;
		};

		at += comment.find("*/").map_or(trimmed.len(), |end| end + 4);
	}
}

/// 文が終わる位置と、`{` で始まるブロックかどうか。引用符と括弧の中の `;` は数えない。
fn statement_end(text: &str) -> Option<(usize, bool)> {
	let mut quote = None;
	let mut depth = 0usize;
	let mut escaped = false;

	for (i, c) in text.char_indices() {
		if escaped {
			escaped = false;
		} else if c == '\\' {
			escaped = true;
		} else if let Some(open) = quote {
			quote = (c != open).then_some(open);
		} else {
			match c {
				'"' | '\'' => quote = Some(c),
				'(' => depth += 1,
				')' => depth = depth.saturating_sub(1),
				';' if depth == 0 => return Some((i + 1, false)),
				'{' if depth == 0 => return Some((i, true)),
				_ => {}
			}
		}
	}

	Some((text.len(), false))
}

/// `"x"`、`url(x)`、`url("x")` の中身と、その後ろの文字列。
fn url(text: &str) -> (String, &str) {
	let (inner, after) = if starts_with_word(text, "url(") {
		let body = &text[4..];
		let end = body.find(')').unwrap_or(body.len());

		(body[..end].trim(), body.get(end + 1..).unwrap_or(""))
	} else {
		let quote = text.chars().next().filter(|c| matches!(c, '"' | '\''));
		let end = quote
			.and_then(|q| text[1..].find(q))
			.map_or(0, |end| end + 2);

		(&text[..end], &text[end..])
	};
	let name = inner.trim_matches(['"', '\'']);

	(name.to_string(), after)
}
