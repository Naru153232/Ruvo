//! 複数の書体をまとめたフォントファイル(TTC と OTC)を、1書体ずつのファイルに分ける。
//!
//! ブラウザの `FontFace` は、まとめたファイルを読めない。書体ごとに使う表を集め、
//! 単独のフォントとして組み直して渡す。

use std::borrow::Cow;

use ttf_parser::{RawFace, Tag};

/// 1ファイルに入る書体の上限。共有する表も書体の数だけ写すため、壊れたファイルの
/// 大きな数でメモリを使い切らないようにする。
const MAX_FACES: u32 = 64;

/// ファイルの先頭にある、版と表の数などの長さ。
const HEADER_LENGTH: usize = 12;

/// 表の名前、検査値、位置、長さを並べた1件の長さ。
const RECORD_LENGTH: usize = 16;

/// 書体ごとのファイルに分ける。まとめたファイルでなければ、渡された内容をそのまま返す。
pub fn split_collection(bytes: &[u8]) -> Result<Vec<Cow<'_, [u8]>>, String> {
	let Some(count) = ttf_parser::fonts_in_collection(bytes) else {
		return Ok(vec![Cow::Borrowed(bytes)]);
	};
	if count == 0 || count > MAX_FACES {
		return Err(format!(
			"書体の数が 1 から {MAX_FACES} の範囲にありません: {count}"
		));
	}

	(0..count)
		.map(|index| {
			let face = RawFace::parse(bytes, index).map_err(|error| error.to_string())?;

			rebuild(&face).map(Cow::Owned)
		})
		.collect()
}

/// 1つの書体が使う表だけを持つファイルを作る。
fn rebuild(face: &RawFace<'_>) -> Result<Vec<u8>, String> {
	let records: Vec<_> = face.table_records.into_iter().collect();
	let is_cff = records
		.iter()
		.any(|record| [*b"CFF ", *b"CFF2"].contains(&record.tag.to_bytes()));
	let mut offset = HEADER_LENGTH + records.len() * RECORD_LENGTH;
	let mut directory = header(is_cff, records.len());
	let mut body = Vec::new();

	for record in records {
		let table = face
			.table(record.tag)
			.ok_or_else(|| format!("フォントの表 {} が壊れています", tag_name(record.tag)))?;
		let padded = table.len().next_multiple_of(4);

		directory.extend(record.tag.to_bytes());
		directory.extend(record.check_sum.to_be_bytes());
		directory.extend((offset as u32).to_be_bytes());
		directory.extend((table.len() as u32).to_be_bytes());

		body.extend(table);
		body.resize(body.len() + padded - table.len(), 0);
		offset += padded;
	}

	directory.extend(body);
	Ok(directory)
}

/// ファイルの先頭を作る。表の数に続く3つの値は、二分探索のために決められた計算の結果。
fn header(is_cff: bool, count: usize) -> Vec<u8> {
	let version = if is_cff { *b"OTTO" } else { [0, 1, 0, 0] };
	let count = count as u16;
	let selector = count.checked_ilog2().unwrap_or(0) as u16;
	let range = (1u16 << selector).saturating_mul(RECORD_LENGTH as u16);
	let rest = count
		.saturating_mul(RECORD_LENGTH as u16)
		.saturating_sub(range);
	let fields = [count, range, selector, rest].map(u16::to_be_bytes);

	[&version[..], &fields.concat()].concat()
}

/// 表の名前を、文章に入れられる形にする。
fn tag_name(tag: Tag) -> String {
	String::from_utf8_lossy(&tag.to_bytes()).into_owned()
}
