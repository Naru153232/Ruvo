//! フォントファイルから、CSS で選ぶための情報を読めることを確かめる。

use velix_shell_web::text::{FontFile, css_string};

/// 必須の表と名前だけを持つ、字形のないフォントを組み立てる。
fn font(names: &[(u16, &str)], weight: u16) -> Vec<u8> {
	let mut head = vec![0; 54];
	head[18..20].copy_from_slice(&1000u16.to_be_bytes());
	let mut hhea = vec![0; 36];
	hhea[34..36].copy_from_slice(&1u16.to_be_bytes());
	let maxp = [0, 0, 0x50, 0, 0, 1].to_vec();
	let mut os2 = vec![0; 78];
	os2[4..6].copy_from_slice(&weight.to_be_bytes());
	let tables = [
		(b"OS/2", os2),
		(b"head", head),
		(b"hhea", hhea),
		(b"maxp", maxp),
		(b"name", name_table(names)),
	];
	let mut offset = 12 + tables.len() * 16;
	let mut file = [0, 1, 0, 0, 0, tables.len() as u8, 0, 0, 0, 0, 0, 0].to_vec();
	let mut body = Vec::new();
	for (tag, mut data) in tables {
		file.extend(tag);
		file.extend([0; 4]);
		file.extend((offset as u32).to_be_bytes());
		file.extend((data.len() as u32).to_be_bytes());
		data.resize(data.len().next_multiple_of(4), 0);
		offset += data.len();
		body.extend(data);
	}
	file.extend(body);
	file
}

/// Windows 向けの UTF-16 の名前だけを持つ表を作る。
fn name_table(names: &[(u16, &str)]) -> Vec<u8> {
	let mut records = Vec::new();
	let mut storage: Vec<u8> = Vec::new();
	for (id, name) in names {
		let text: Vec<u8> = name.encode_utf16().flat_map(u16::to_be_bytes).collect();
		for value in [3, 1, 0x409, *id, text.len() as u16, storage.len() as u16] {
			records.extend(value.to_be_bytes());
		}
		storage.extend(text);
	}
	let count = names.len() as u16;
	let header = [0, count, 6 + count * 12].map(u16::to_be_bytes);
	[header.concat(), records, storage].concat()
}

/// まとまり全体の名前を優先し、別名を重複なく返す。
#[test]
fn prefers_the_typographic_family() {
	let names = [(1, "Demo Bold"), (16, "Demo"), (16, "デモ"), (16, "Demo")];
	let file = FontFile::parse(&font(&names, 700)).unwrap();
	assert_eq!(file.families, ["Demo", "デモ"]);
	assert_eq!((file.weight.as_str(), file.italic), ("700", false));
	let file = FontFile::parse(&font(&[(1, "Old")], 400)).unwrap();
	assert_eq!(file.families, ["Old"]);
}

/// フォントでないものと、名前のないものを断る。
#[test]
fn rejects_unusable_files() {
	assert!(FontFile::parse(b"not a font").is_err());
	assert!(FontFile::parse(&font(&[], 400)).is_err());
}

/// 名前に引用符があっても、CSS の文字列として閉じる。
#[test]
fn quotes_names_for_css() {
	assert_eq!(css_string("ヒラギノ"), "\"ヒラギノ\"");
	assert_eq!(css_string("a\"b\\c\n"), "\"a\\\"b\\\\c\\a \"");
}
