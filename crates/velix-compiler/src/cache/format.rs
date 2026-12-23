//! 保存ファイルの形式。先頭の 3 行で形式、コンパイラの版、本体の検査値を示し、
//! 本体は「バイト数、改行、内容、改行」の並びにして、エスケープなしで読み書きする。

use crate::UiCounts;
use crate::script::{Import, Script};

const MAGIC: &str = "velix-compiler-cache 1";

/// 変換結果を決める入力。保存した値と完全に一致したときだけ再利用する。
pub(super) struct Input<'a> {
	pub version: &'a str,
	pub id: &'a str,
	pub entry: bool,
	pub source: &'a str,
}

/// 8 バイトずつ混ぜる検査値。途中で切れた書き込みや内容の破損を検出する。
/// 掛ける数が奇数なので、1 つの区切りだけが変わった場合は必ず値が変わる。
pub(super) fn checksum(bytes: &[u8]) -> u64 {
	let mut hash = 0xcbf2_9ce4_8422_2325_u64 ^ bytes.len() as u64;
	let mut chunks = bytes.chunks_exact(8);

	for chunk in &mut chunks {
		let word = u64::from_le_bytes(chunk.try_into().expect("8 bytes"));
		hash = (hash ^ word)
			.wrapping_mul(0x0000_0100_0000_01b3)
			.rotate_left(29);
	}

	for byte in chunks.remainder() {
		hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3);
	}

	hash
}

/// 長さを付けて 1 項目を書く。
fn field(out: &mut Vec<u8>, value: &str) {
	out.extend_from_slice(value.len().to_string().as_bytes());
	out.push(b'\n');
	out.extend_from_slice(value.as_bytes());
	out.push(b'\n');
}

/// 入力と変換結果を 1 つのファイルの内容にする。
pub(super) fn encode(input: &Input<'_>, script: &Script) -> Vec<u8> {
	let size = input.source.len() + script.code.len() + script.map.as_ref().map_or(0, String::len);
	let mut body = Vec::with_capacity(size + 256);
	field(&mut body, input.id);
	field(&mut body, if input.entry { "1" } else { "0" });
	field(&mut body, input.source);
	field(&mut body, &script.code);
	field(&mut body, if script.map.is_some() { "1" } else { "0" });
	field(&mut body, script.map.as_deref().unwrap_or_default());
	let ui = script.ui.map_or(String::new(), |ui| {
		format!(
			"{},{},{}",
			ui.static_elements, ui.dynamic_elements, ui.static_leaves
		)
	});
	field(&mut body, &ui);
	field(&mut body, &script.imports.len().to_string());

	for import in &script.imports {
		field(&mut body, &import.specifier);
		field(&mut body, &import.id);
	}

	let head = format!("{MAGIC}\n{}\n{:016x}\n", input.version, checksum(&body));
	let mut out = Vec::with_capacity(head.len() + body.len());
	out.extend_from_slice(head.as_bytes());
	out.append(&mut body);
	out
}

/// 読み込んだ内容を先頭から順に取り出す。
struct Reader<'a> {
	rest: &'a [u8],
}

impl<'a> Reader<'a> {
	/// 改行までの 1 行を取り出す。
	fn line(&mut self) -> Option<&'a str> {
		let end = self.rest.iter().position(|byte| *byte == b'\n')?;
		let (line, rest) = self.rest.split_at(end);
		self.rest = &rest[1..];
		std::str::from_utf8(line).ok()
	}

	/// 長さを読んで 1 項目を取り出す。長さが残りを超えていれば破損とみなす。
	fn field(&mut self) -> Option<&'a str> {
		let length: usize = self.line()?.parse().ok()?;

		if length >= self.rest.len() || self.rest[length] != b'\n' {
			return None;
		}

		let (value, rest) = self.rest.split_at(length);
		self.rest = &rest[1..];
		std::str::from_utf8(value).ok()
	}

	/// "1" か "0" の項目を読む。
	fn flag(&mut self) -> Option<bool> {
		match self.field()? {
			"1" => Some(true),
			"0" => Some(false),
			_ => None,
		}
	}
}

/// JSX の集計を読む。空なら集計なし。
fn ui(text: &str) -> Option<Option<UiCounts>> {
	if text.is_empty() {
		return Some(None);
	}

	let mut numbers = text.split(',').map(|n| n.parse::<usize>().ok());
	let counts = UiCounts {
		static_elements: numbers.next()??,
		dynamic_elements: numbers.next()??,
		static_leaves: numbers.next()??,
	};

	numbers.next().is_none().then_some(Some(counts))
}

/// 保存内容が `input` の変換結果ならそれを返す。版や入力の違い、破損では None。
pub(super) fn decode(bytes: &[u8], input: &Input<'_>) -> Option<Script> {
	let mut reader = Reader { rest: bytes };

	if reader.line()? != MAGIC || reader.line()? != input.version {
		return None;
	}

	let expected = u64::from_str_radix(reader.line()?, 16).ok()?;

	if checksum(reader.rest) != expected {
		return None;
	}

	if reader.field()? != input.id
		|| reader.flag()? != input.entry
		|| reader.field()? != input.source
	{
		return None;
	}

	let code = reader.field()?.to_string();
	let has_map = reader.flag()?;
	let map = reader.field()?;
	let ui = ui(reader.field()?)?;
	let count: usize = reader.field()?.parse().ok()?;
	// 件数が壊れていても、残りのバイト数を超える確保はしない。
	let mut imports = Vec::with_capacity(count.min(reader.rest.len() / 4));

	for _ in 0..count {
		imports.push(Import {
			specifier: reader.field()?.to_string(),
			id: reader.field()?.to_string(),
		});
	}

	reader.rest.is_empty().then(|| Script {
		ui,
		code,
		map: has_map.then(|| map.to_string()),
		imports,
	})
}
