//! 実際の保存領域と作業スレッドでアプリ専用ファイルの挙動を検証する。
#![cfg(feature = "files")]

mod common;
use common::{run, store};
use ruvo_platform::{
	FILE_COUNT, FILE_TEXT_BYTES,
	FileOp::{List, Read, Remove, Write},
	StorageError as Error,
	StorageOp::{self, File},
};
use std::fs;
use tempfile::tempdir;

/// テスト用の文字列から書き込み依頼を作る。
fn write(name: &str, text: &str, overwrite: bool) -> StorageOp {
	File(Write {
		name: name.into(),
		text: text.into(),
		overwrite,
	})
}

/// 未作成、空文字列、再起動後、削除後を区別する。OS が名前を正規化しても衝突させない。
#[test]
fn persists_text_and_exact_names() {
	let dir = tempdir().unwrap();
	let mut first = store(&dir, "a");
	let name = "波🌊.txt";
	let read = || File(Read(name.into()));

	assert_eq!(run(&mut first, read()), Ok(None));
	assert_eq!(run(&mut first, write(name, "", false)), Ok(None));
	assert_eq!(run(&mut first, read()), Ok(Some("".into())));
	assert_eq!(run(&mut first, write(name, "x", false)), Err(Error::Exists));
	assert_eq!(run(&mut first, read()), Ok(Some("".into())));
	let text = "\u{feff}雨の音\r\n\0🫧";

	assert_eq!(run(&mut first, write(name, text, true)), Ok(None));

	for key in ["が", "か\u{3099}", "a", "A", "\u{e000}", "🪟"] {
		run(&mut first, write(key, key, false)).unwrap();
	}

	drop(first);
	assert_eq!(run(&mut store(&dir, "b"), read()), Ok(None));
	let mut app = store(&dir, "a");

	assert_eq!(run(&mut app, read()), Ok(Some(text.into())));
	let list = run(&mut app, File(List)).unwrap().unwrap();
	let names: Vec<String> = serde_json::from_str(&list).unwrap();

	assert_eq!(
		names,
		["A", "a", "か\u{3099}", "が", name, "🪟", "\u{e000}"]
	);

	for _ in 0..2 {
		assert_eq!(run(&mut app, File(Remove(name.into()))), Ok(None));
	}

	assert_eq!(run(&mut app, read()), Ok(None));
}

/// JS を経由しない送信も、パスや範囲外の入力ならディスクに触れる前に断る。
#[test]
fn invalid_names_and_limits() {
	let dir = tempdir().unwrap();
	let mut app = store(&dir, "app");

	for key in [
		"",
		"..",
		".a",
		"a/b",
		"a\\b",
		"a:b",
		"\0",
		"\u{85}",
		"a ",
		"\u{feff}b",
	] {
		assert_eq!(run(&mut app, write(key, "x", true)), Err(Error::Invalid));
		assert_eq!(run(&mut app, File(Remove(key.into()))), Err(Error::Invalid));
	}

	assert_eq!(
		run(&mut app, File(Read("波".repeat(33)))),
		Err(Error::TooLarge)
	);
	let text = "🌊".repeat(FILE_TEXT_BYTES / 4);

	assert_eq!(
		run(&mut app, write("x", &(text.clone() + "x"), false)),
		Err(Error::TooLarge)
	);
	assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
	let key = "波".repeat(32);

	run(&mut app, write(&key, &text, false)).unwrap();
	assert_eq!(run(&mut app, File(Read(key))), Ok(Some(text)));
}

/// 満杯でも既存ファイルは差し替えられ、削除すればまた一件作成できる。
#[test]
fn full_directory() {
	let dir = tempdir().unwrap();
	let mut app = store(&dir, "app");

	for i in 0..FILE_COUNT {
		run(&mut app, write(&i.to_string(), "a", false)).unwrap();
	}

	assert_eq!(
		run(&mut app, write("more", "x", true)),
		Err(Error::TooLarge)
	);
	assert_eq!(run(&mut app, write("0", "b", true)), Ok(None));
	run(&mut app, File(Remove("0".into()))).unwrap();
	run(&mut app, write("more", "x", false)).unwrap();
}

/// 不正な本文は空として返さない。無関係なファイルを一覧や削除の対象にしない。
#[test]
fn invalid_data_and_unknown_entries() {
	let dir = tempdir().unwrap();
	let mut app = store(&dir, "a");
	let read = || File(Read("x".into()));

	run(&mut app, write("x", "ok", false)).unwrap();
	let folder = dir.path().join("RuvoStorage/a/files-v1");

	for key in [
		"zzz.txt",
		"ff.txt",
		"2e2e.txt",
		"write-v1.pending",
		"61.TXT",
	] {
		fs::write(folder.join(key), b"other").unwrap();
	}

	assert_eq!(run(&mut app, File(List)), Ok(Some(r#"["x"]"#.into())));
	let path = folder.join("78.txt");

	for bytes in [vec![0xff], vec![0; FILE_TEXT_BYTES + 1]] {
		fs::write(&path, &bytes).unwrap();
		assert_eq!(run(&mut app, read()), Err(Error::Corrupt));
		let compare = File(ruvo_platform::FileOp::CompareAndSwap {
			name: "x".into(),
			expected: None,
			text: "new".into(),
		});

		assert_eq!(run(&mut app, compare), Err(Error::Corrupt));
		assert_eq!(run(&mut app, write("x", "new", false)), Err(Error::Exists));
		assert_eq!(fs::read(&path).unwrap(), bytes);
	}
}

/// 領域外のファイルへのリンクは列挙、読み込み、差し替え、削除のすべてで拒否する。
#[cfg(unix)]
#[test]
fn refuses_links() {
	let dir = tempdir().unwrap();
	let mut app = store(&dir, "a");
	let outside = dir.path().join("unrelated");

	fs::write(&outside, b"unchanged").unwrap();
	run(&mut app, File(List)).unwrap();
	let path = dir.path().join("RuvoStorage/a/files-v1/78.txt");

	for hard in [true, false] {
		if hard {
			fs::hard_link(&outside, &path).unwrap();
		} else {
			std::os::unix::fs::symlink(&outside, &path).unwrap();
		}

		for op in [
			File(List),
			File(Read("x".into())),
			write("x", "", true),
			File(Remove("x".into())),
		] {
			assert_eq!(run(&mut app, op), Err(Error::Denied));
		}

		assert_eq!(fs::read(&outside).unwrap(), b"unchanged");
		fs::remove_file(&path).unwrap();
	}
}

/// 設定辞書の内容や破損が同名のファイルに影響しないことを確かめる。
#[cfg(feature = "settings")]
#[test]
fn independent_of_settings() {
	let dir = tempdir().unwrap();
	let mut app = store(&dir, "a");
	let key = "settings-v1.json";

	run(&mut app, StorageOp::Set(key.into(), "settings".into())).unwrap();
	run(&mut app, write(key, "file", false)).unwrap();
	assert_eq!(
		run(&mut app, StorageOp::Get(key.into())),
		Ok(Some("settings".into()))
	);
	fs::write(dir.path().join("RuvoStorage/a/settings-v1.json"), b"broken").unwrap();
	assert_eq!(
		run(&mut app, File(Read(key.into()))),
		Ok(Some("file".into()))
	);
}

/// 別の作業スレッドが同じ旧版を見ていても、一方の書き込みだけが成功する。
#[test]
fn compare_and_swap_serializes_across_stores() {
	use common::result;
	use ruvo_platform::{FileOp, StorageBackend};

	let dir = tempdir().unwrap();
	let mut a = store(&dir, "app");
	let mut b = store(&dir, "app");
	let replace = |expected: Option<&str>, text: &str| {
		File(FileOp::CompareAndSwap {
			name: "表".to_owned(),
			expected: expected.map(str::to_owned),
			text: text.to_owned(),
		})
	};
	let ok = Ok(Some("1".to_string()));

	assert_eq!(run(&mut a, replace(None, "")), ok);
	assert_eq!(run(&mut b, replace(None, "未作成の場合のみ")), Ok(None));

	a.submit(10, replace(Some(""), "A")).unwrap();
	b.submit(11, replace(Some(""), "B")).unwrap();
	let left = result(&mut a, 10);
	let right = result(&mut b, 11);

	assert!(left.is_ok() && right.is_ok());
	assert_ne!(left == ok, right == ok);
	let current = run(&mut a, File(Read("表".to_owned()))).unwrap().unwrap();

	assert_eq!(current, if left == ok { "A" } else { "B" });
	assert_eq!(run(&mut b, replace(Some(""), "古い版")), Ok(None));
	assert_eq!(run(&mut b, replace(Some(&current), "AB")), ok);
	assert_eq!(
		run(&mut a, File(Read("表".to_owned()))),
		Ok(Some("AB".into()))
	);
	assert_eq!(
		run(&mut a, replace(Some(&"x".repeat(FILE_TEXT_BYTES + 1)), "x")),
		Err(Error::TooLarge)
	);
}
