//! ネイティブの型を TS の型に対応させる。

/// `<`、`(`、`[`、`{` の中を除いて、`separator` で分ける。
pub(super) fn split(text: &str, separator: char) -> Vec<&str> {
	let mut parts = Vec::new();
	let mut depth = 0usize;
	let mut start = 0;
	let mut before = ' ';

	for (index, letter) in text.char_indices() {
		match letter {
			'<' | '(' | '[' | '{' => depth += 1,
			// `->` は括弧ではない。
			'>' if before == '-' => {}
			'>' | ')' | ']' | '}' => depth = depth.saturating_sub(1),
			_ if letter == separator && depth == 0 => {
				parts.push(text[start..index].trim());
				start = index + letter.len_utf8();
			}
			_ => {}
		}

		before = letter;
	}

	let last = text[start..].trim();

	if !last.is_empty() || !parts.is_empty() {
		parts.push(last);
	}

	parts
}

/// `Name<A, B>` を名前と引数に分ける。
fn generic(text: &str) -> Option<(&str, Vec<&str>)> {
	let inner = text.strip_suffix('>')?;
	let (name, inner) = inner.split_once('<')?;

	Some((name.trim(), split(inner, ',')))
}

/// 配列の型。`|` を含む要素は括弧で囲む。
fn array(item: &str) -> String {
	if item.contains(' ') {
		format!("({item})[]")
	} else {
		format!("{item}[]")
	}
}

/// 名前で引ける値の型。
fn record(item: &str) -> String {
	format!("Record<string, {item}>")
}

/// 値がないことのある型。
fn optional(item: &str) -> String {
	format!("{item} | null")
}

/// 渡せない型の説明。
fn refuse(text: &str) -> String {
	format!("{text} は TS との受け渡しに使えません。数、文字列、真偽値、配列、辞書を使ってください")
}

/// Swift の型。知らない型は Codable とみなし、TS では any にする。
pub(super) fn swift(text: &str, known: &[String]) -> Result<String, String> {
	let text = text.trim();

	if known.iter().any(|name| name == text) {
		return Ok(text.into());
	}

	if matches!(text, "Void" | "()") {
		return Ok("void".into());
	}

	if text.contains("->") || text.starts_with('(') || text.starts_with("inout ") {
		return Err(refuse(text));
	}

	if let Some(inner) = text.strip_suffix('?') {
		return Ok(optional(&swift(inner, known)?));
	}

	if let Some(inner) = text.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
		return Ok(match split(inner, ':').as_slice() {
			[key, value] if *key == "String" => record(&swift(value, known)?),
			[item] => array(&swift(item, known)?),
			_ => return Err(refuse(text)),
		});
	}

	Ok(match text {
		"String" | "Data" | "URL" | "UUID" => "string",
		"Int" | "Int8" | "Int16" | "Int32" | "Int64" | "UInt" | "UInt8" | "UInt16" | "UInt32"
		| "UInt64" | "Double" | "Float" | "CGFloat" | "Date" | "TimeInterval" => "number",
		"Bool" => "boolean",
		_ => "any",
	}
	.into())
}

/// Java と Kotlin の型。
pub(super) fn jvm(text: &str, known: &[String]) -> Result<String, String> {
	let text = text.trim();

	if known.iter().any(|name| name == text) {
		return Ok(text.into());
	}

	if text.contains("->") || text.ends_with("...") {
		return Err(refuse(text));
	}

	if let Some(inner) = text.strip_suffix('?') {
		return Ok(optional(&jvm(inner, known)?));
	}

	if text.replace(' ', "") == "byte[]" {
		return Ok("string".into());
	}

	if let Some(inner) = text.strip_suffix("[]") {
		return Ok(array(&jvm(inner, known)?));
	}

	if let Some((name, arguments)) = generic(text) {
		let name = name.rsplit('.').next().unwrap_or(name);

		return Ok(match (name, arguments.as_slice()) {
			(
				"List" | "ArrayList" | "MutableList" | "Collection" | "Set" | "MutableSet"
				| "Array" | "Iterable",
				[item],
			) => array(&jvm(item, known)?),
			("Map" | "HashMap" | "LinkedHashMap" | "MutableMap", [key, value])
				if *key == "String" =>
			{
				record(&jvm(value, known)?)
			}
			_ => return Err(refuse(text)),
		});
	}

	Ok(match text.rsplit('.').next().unwrap_or(text) {
		"void" | "Void" | "Unit" => "void",
		"String" | "CharSequence" | "char" | "Character" | "Char" | "ByteArray" => "string",
		"byte" | "short" | "int" | "long" | "float" | "double" | "Byte" | "Short" | "Integer"
		| "Int" | "Long" | "Float" | "Double" | "Number" => "number",
		"boolean" | "Boolean" => "boolean",
		"IntArray" | "LongArray" | "FloatArray" | "DoubleArray" => "number[]",
		"JSONObject" => "Record<string, any>",
		"JSONArray" => "any[]",
		"Object" | "Any" => "any",
		_ => return Err(refuse(text)),
	}
	.into())
}

/// C++ の型。`const` と参照は、値の受け渡しでは区別しない。
pub(super) fn cpp(text: &str, known: &[String]) -> Result<String, String> {
	let plain = text.replace('&', " ").replace("std::", "");
	let plain = plain
		.split_whitespace()
		.filter(|word| !matches!(*word, "const" | "inline"))
		.collect::<Vec<_>>()
		.join(" ");

	if known.contains(&plain) {
		return Ok(plain);
	}

	if plain.contains('*') {
		return Err(refuse(text));
	}

	if let Some((name, arguments)) = generic(&plain) {
		return Ok(match (name, arguments.as_slice()) {
			("vector", [item]) => array(&cpp(item, known)?),
			("optional", [item]) => optional(&cpp(item, known)?),
			("map" | "unordered_map", [key, value]) if *key == "string" => {
				record(&cpp(value, known)?)
			}
			_ => return Err(refuse(text)),
		});
	}

	Ok(match plain.as_str() {
		"void" => "void",
		"bool" => "boolean",
		"string" => "string",
		"velix::Json" => "any",
		"short" | "int" | "long" | "long long" | "unsigned" | "unsigned int" | "unsigned long"
		| "unsigned long long" | "float" | "double" | "size_t" | "int8_t" | "int16_t"
		| "int32_t" | "int64_t" | "uint8_t" | "uint16_t" | "uint32_t" | "uint64_t" => "number",
		_ => return Err(refuse(text)),
	}
	.into())
}
