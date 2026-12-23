//! フォントファイルから、CSS で選ぶための情報を読めることを確かめる。

use std::cell::RefCell;
use std::rc::Rc;

use velix_platform::TextSystem;
use velix_shell_web::text::{
	BrowserText, FontFile, FontKey, FontMetrics, Measure, css_string, split_collection,
};

/// 登録された書体の名前を記録する。文字の計測には使わない。
struct Recorder(Rc<RefCell<Vec<String>>>);

impl Measure for Recorder {
	/// この検査では測らない。
	fn width(&self, _: &FontKey, _: f32, _: &str) -> f32 {
		0.0
	}

	/// この検査では測らない。
	fn metrics(&self, _: &FontKey) -> FontMetrics {
		FontMetrics {
			ascent: 0.0,
			descent: 0.0,
		}
	}

	/// 渡された内容が単独のフォントであることも確かめる。
	fn add_font(&self, file: &FontFile, bytes: &[u8]) -> Result<(), String> {
		assert_eq!(FontFile::parse(bytes).as_ref(), Ok(file));

		if file.families == ["Broken"] {
			return Err("読めません".to_owned());
		}

		self.0.borrow_mut().push(file.families.concat());
		Ok(())
	}
}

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

/// 1書体ずつのファイルをつなぎ、位置をずらして1つのファイルにまとめる。
fn collection(fonts: &[Vec<u8>]) -> Vec<u8> {
	let mut start = 12 + fonts.len() * 4;
	let mut file = [
		b"ttcf",
		&[0, 1, 0, 0][..],
		&(fonts.len() as u32).to_be_bytes(),
	]
	.concat();
	let mut body = Vec::new();

	for font in fonts {
		let mut font = font.clone();
		let count = usize::from(font[5]);

		for index in 0..count {
			let place = 12 + index * 16 + 8;
			let offset = u32::from_be_bytes(font[place..place + 4].try_into().unwrap());

			font[place..place + 4].copy_from_slice(&(offset + start as u32).to_be_bytes());
		}

		file.extend((start as u32).to_be_bytes());
		start += font.len();
		body.extend(font);
	}

	file.extend(body);
	file
}

/// まとめたファイルから、元の書体をすべて取り出す。
#[test]
fn splits_a_collection() {
	let fonts = [font(&[(1, "Mincho")], 400), font(&[(1, "Gothic")], 700)];
	let file = collection(&fonts);
	let parts = split_collection(&file).unwrap();
	let faces: Vec<_> = parts
		.iter()
		.map(|part| FontFile::parse(part).unwrap())
		.map(|face| (face.families.concat(), face.weight))
		.collect();

	assert_eq!(
		faces,
		[
			("Mincho".to_owned(), "400".to_owned()),
			("Gothic".to_owned(), "700".to_owned())
		]
	);
	assert_eq!(parts[0].len(), fonts[0].len());
}

/// まとめていないファイルは写さず、壊れたファイルと多すぎる書体は断る。
#[test]
fn keeps_single_fonts_and_rejects_broken_collections() {
	let single = font(&[(1, "Mincho")], 400);
	assert_eq!(split_collection(&single).unwrap(), [&single[..]]);

	let mut file = collection(&[single]);
	file.truncate(file.len() - 8);
	assert!(split_collection(&file).is_err());

	let many = vec![font(&[(1, "Mincho")], 400); 65];
	assert!(split_collection(&collection(&many)).is_err());
}

/// 先頭の版と、表の数から決まる値を、形式の規則どおりに書く。
#[test]
fn writes_the_header() {
	let truetype = collection(&[font(&[(1, "Mincho")], 400)]);
	let parts = split_collection(&truetype).unwrap();
	// 表が5つなら、4つ分の大きさが 64、その対数が 2、残りが 16。
	assert_eq!(parts[0][..12], [0, 1, 0, 0, 0, 5, 0, 64, 0, 2, 0, 16]);

	let mut cff = font(&[(1, "Mincho")], 400);
	cff[12..16].copy_from_slice(b"CFF ");
	let cff = collection(&[cff]);
	assert_eq!(split_collection(&cff).unwrap()[0][..4], *b"OTTO");
}

/// 同じ範囲を何度も指す小さなファイルを、写す前に断る。
#[test]
fn rejects_collections_that_expand_too_much() {
	const LENGTH: u32 = 1024 * 1024;
	let mut file = [b"ttcf", &[0, 1, 0, 0][..], &64u32.to_be_bytes()].concat();
	let directory = 12 + 64 * 4u32;

	for _ in 0..64 {
		file.extend(directory.to_be_bytes());
	}

	file.extend([0, 1, 0, 0, 0, 20, 0, 0, 0, 0, 0, 0]);

	for index in 0..20u8 {
		file.extend([b'T', b'A', b'B', b'A' + index]);
		file.extend([0; 8]);
		file.extend(LENGTH.to_be_bytes());
	}

	file.resize(LENGTH as usize, 0);
	assert!(split_collection(&file).is_err());
}

/// まとめたファイルのすべての書体を登録し、同じ名前は一度だけ返す。
#[test]
fn registers_every_face() {
	let added = Rc::new(RefCell::new(Vec::new()));
	let mut text = BrowserText::new(Recorder(added.clone()));
	let file = collection(&[
		font(&[(1, "Mincho")], 400),
		font(&[(1, "Mincho")], 700),
		font(&[(1, "Gothic")], 400),
	]);

	assert_eq!(text.register_font(file).unwrap(), ["Mincho", "Gothic"]);
	assert_eq!(*added.borrow(), ["Mincho", "Mincho", "Gothic"]);
}

/// 一部を断られても残りの名前を返して再配置させ、すべて断られたときだけ失敗にする。
#[test]
fn keeps_accepted_faces() {
	let added = Rc::new(RefCell::new(Vec::new()));
	let mut text = BrowserText::new(Recorder(added.clone()));
	let broken = font(&[(1, "Broken")], 400);
	let file = collection(&[
		font(&[(1, "Mincho")], 400),
		broken.clone(),
		font(&[(1, "Gothic")], 400),
	]);

	assert_eq!(text.register_font(file).unwrap(), ["Mincho", "Gothic"]);
	assert_eq!(*added.borrow(), ["Mincho", "Gothic"]);
	assert!(text.register_font(broken).is_err());
}
