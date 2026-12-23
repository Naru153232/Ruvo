//! 設定とファイル操作のテストで使う実際の作業スレッドと一時ディレクトリ。

use std::time::{Duration, Instant};

use tempfile::TempDir;
use velix_platform::{StorageBackend, StorageOp, StorageResult};
use velix_storage::FileStorage;

/// 空のテスト専用ディレクトリに新しいストアを作る。
pub fn store(temp: &TempDir, name: &str) -> FileStorage {
	FileStorage::new(temp.path().to_owned(), name).unwrap()
}

/// 本番のイベントループに代わって完了を待つ。失敗時に無限待ちしない。
pub fn result(storage: &mut FileStorage, expected: u64) -> StorageResult {
	// Miri は命令を一つずつ解釈するので、同じ処理に数十秒かかる。
	let limit = Duration::from_secs(if cfg!(miri) { 600 } else { 5 });
	let start = Instant::now();

	loop {
		if let Some((id, reply)) = storage.poll() {
			assert_eq!(id, expected);
			return reply;
		}

		assert!(start.elapsed() < limit);
		std::thread::sleep(Duration::from_millis(1));
	}
}

/// 一件だけ受け付けて結果を受け取る。
pub fn run(storage: &mut FileStorage, op: StorageOp) -> StorageResult {
	storage.submit(1, op)?;
	let reply = result(storage, 1);

	assert!(!storage.pending());
	reply
}
