//! アプリから利用する順序、領域の分離、破損や上限を超えた書き込みの拒否を検証する。

use std::fs;
use std::time::{Duration, Instant};

use tempfile::{TempDir, tempdir};
use velix_platform::{
	STORAGE_IN_FLIGHT, STORAGE_VALUE_BYTES, StorageBackend, StorageError as Error,
	StorageOp::{self, Get, Remove, Set},
	StorageResult,
};
use velix_storage::FileStorage;

/// 空のテスト専用ディレクトリに新しいストアを作る。
fn store(temp: &TempDir, name: &str) -> FileStorage {
	FileStorage::new(temp.path().to_owned(), name).unwrap()
}

/// 本番のイベントループに代わって完了を待つ。失敗時に無限待ちしない。
fn result(storage: &mut FileStorage, expected: u64) -> StorageResult {
	let start = Instant::now();
	loop {
		if let Some((id, reply)) = storage.poll() {
			assert_eq!(id, expected);
			return reply;
		}
		assert!(start.elapsed() < Duration::from_secs(5));
		std::thread::sleep(Duration::from_millis(1));
	}
}

/// 一件だけ受け付けて結果を受け取る。
fn run(storage: &mut FileStorage, op: StorageOp) -> StorageResult {
	storage.submit(1, op)?;
	let reply = result(storage, 1);
	assert!(!storage.pending());
	reply
}

/// 日本語のキーと値を再起動後に読み、別のアプリとは共有しない。
#[test]
fn persists_per_application() {
	let temp = tempdir().unwrap();
	let mut first = store(&temp, "app-a");
	let key = "本/../の題名".to_owned();
	assert_eq!(run(&mut first, Get(key.clone())), Ok(None));
	assert_eq!(
		run(&mut first, Set(key.clone(), "波の手紙📘".into())),
		Ok(None)
	);
	drop(first);
	let mut second = store(&temp, "app-b");
	assert_eq!(run(&mut second, Get(key.clone())), Ok(None));
	let mut reopened = store(&temp, "app-a");
	assert_eq!(
		run(&mut reopened, Get(key.clone())),
		Ok(Some("波の手紙📘".into()))
	);
	assert_eq!(run(&mut reopened, Remove(key.clone())), Ok(None));
	assert_eq!(run(&mut reopened, Get(key)), Ok(None));
	assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
}

/// 受理した順番で結果を受け取り、完了後に再び同じ番号を使える。
#[test]
fn ordered_results_and_backpressure() {
	let temp = tempdir().unwrap();
	let mut storage = store(&temp, "ordered");
	storage.submit(1, Set("key".into(), "a".into())).unwrap();
	assert_eq!(storage.submit(1, Get("key".into())), Err(Error::Invalid));
	for id in 2..=STORAGE_IN_FLIGHT {
		storage.submit(id as u64, Get("key".into())).unwrap();
	}
	assert_eq!(storage.submit(0, Get("key".into())), Err(Error::Busy));
	assert_eq!(result(&mut storage, 1), Ok(None));
	for id in 2..=STORAGE_IN_FLIGHT {
		assert_eq!(result(&mut storage, id as u64), Ok(Some("a".into())));
	}
	assert!(!storage.pending());
	assert!(storage.poll().is_none());
	assert_eq!(run(&mut storage, Set("key".into(), "".into())), Ok(None));
	assert_eq!(run(&mut storage, Get("key".into())), Ok(Some("".into())));
}

/// キーや値が不正なときにはファイルもスレッドも作らない。
#[test]
fn validates_before_opening() {
	let temp = tempdir().unwrap();
	for scope in ["", ".", "..", "../app", "app/sub", "設定", "/test"] {
		assert!(FileStorage::new(temp.path().to_owned(), scope).is_none());
		assert!(FileStorage::for_project(temp.path().to_owned(), scope).is_none());
	}
	for scope in ["a".repeat(63), "b".repeat(65), "z".repeat(64)] {
		assert!(FileStorage::for_project(temp.path().to_owned(), &scope).is_none());
	}
	assert!(FileStorage::for_project(temp.path().to_owned(), &"9f".repeat(32)).is_some());
	let mut storage = store(&temp, "app-a");
	for key in ["", "  ", "bad\0key"] {
		assert_eq!(run(&mut storage, Get(key.into())), Err(Error::Invalid));
	}
	assert_eq!(
		run(&mut storage, Get("波".repeat(33))),
		Err(Error::TooLarge)
	);
	let huge = Set("ok".into(), "a".repeat(STORAGE_VALUE_BYTES + 1));
	assert_eq!(run(&mut storage, huge), Err(Error::TooLarge));
	assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 0);
}

/// 読めないファイルを壊さず、容量超過時に以前の値を残す。
#[test]
fn preserves_original_on_error() {
	let temp = tempdir().unwrap();
	let mut storage = store(&temp, "capacity");
	let path = temp.path().join("VelixStorage/capacity/settings-v1.json");
	run(&mut storage, Set("key".into(), "a".into())).unwrap();
	fs::write(&path, b"not json").unwrap();
	assert_eq!(
		run(&mut storage, Set("key".into(), "b".into())),
		Err(Error::Corrupt)
	);
	assert_eq!(fs::read(&path).unwrap(), b"not json");
	let items: std::collections::BTreeMap<_, _> = (0..256).map(|i| (i.to_string(), "a")).collect();
	let bytes = serde_json::to_vec(&items).unwrap();
	fs::write(&path, &bytes).unwrap();
	assert_eq!(
		run(&mut storage, Set("more".into(), "b".into())),
		Err(Error::TooLarge)
	);
	assert_eq!(fs::read(&path).unwrap(), bytes);
}

/// 専用領域の代わりに置かれたリンクの先へ書き込まない。
#[cfg(unix)]
#[test]
fn rejects_linked_directory() {
	let temp = tempdir().unwrap();
	let another = tempdir().unwrap();
	std::os::unix::fs::symlink(another.path(), temp.path().join("VelixStorage")).unwrap();
	let mut storage = store(&temp, "app");
	assert_eq!(
		run(&mut storage, Set("key".into(), "b".into())),
		Err(Error::Denied)
	);
	assert_eq!(fs::read_dir(another.path()).unwrap().count(), 0);
}
