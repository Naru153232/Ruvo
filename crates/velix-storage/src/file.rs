//! 1 領域を一つの JSON 辞書で管理する。キーをファイル名やパスとして解釈しない。

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use velix_platform::{StorageError as Error, StorageOp, StorageResult};

const MAX_BYTES: u64 = 1024 * 1024;
const MAX_KEYS: usize = 256;
const FILE: &str = "settings-v1.json";
type Settings = BTreeMap<String, String>;

/// プラットフォーム固有のエラー情報やファイル名はプロセス外に出さない。
fn io_error(error: io::Error) -> Error {
	match error.kind() {
		ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => Error::Denied,
		ErrorKind::StorageFull | ErrorKind::QuotaExceeded => Error::TooLarge,
		_ => Error::Io,
	}
}

/// 親の下に専用ディレクトリを一階層だけ作り、シンボリックリンクを拒否する。
fn directory(parent: &Path, name: &str) -> Result<PathBuf, Error> {
	let path = parent.join(name);
	let mut builder = fs::DirBuilder::new();
	#[cfg(unix)]
	{
		use std::os::unix::fs::DirBuilderExt;
		builder.mode(0o700);
	}
	match builder.create(&path) {
		Ok(()) => {}
		Err(error) if error.kind() == ErrorKind::AlreadyExists => {
			if !fs::symlink_metadata(&path).map_err(io_error)?.is_dir() {
				return Err(Error::Denied);
			}
		}
		Err(error) => return Err(io_error(error)),
	}
	Ok(path)
}

/// 領域内の通常ファイルだけを開く。リンクやデバイスには読み書きしない。
fn exists(path: &Path) -> Result<bool, Error> {
	match fs::symlink_metadata(path) {
		Ok(meta) if meta.is_file() => Ok(true),
		Ok(_) => Err(Error::Denied),
		Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
		Err(error) => Err(io_error(error)),
	}
}

/// 同じアプリの別ウィンドウや別プロセスとの書き込み競合を避ける。
fn lock(path: &Path) -> Result<File, Error> {
	let present = exists(path)?;
	let file = OpenOptions::new()
		.read(true)
		.write(true)
		.create_new(!present)
		.open(path)
		.map_err(|e| match e.kind() {
			ErrorKind::AlreadyExists => Error::Busy,
			_ => io_error(e),
		})?;
	file.try_lock().map_err(|e| match e {
		fs::TryLockError::WouldBlock => Error::Busy,
		fs::TryLockError::Error(error) => io_error(error),
	})?;
	Ok(file)
}

/// 壊れた既存ファイルや異なる形式の内容は空の辞書とみなさず、呼び出し元に伝える。
fn load(path: &Path) -> Result<Settings, Error> {
	if !exists(path)? {
		return Ok(Settings::new());
	}
	let mut bytes = Vec::new();
	File::open(path)
		.map_err(io_error)?
		.take(MAX_BYTES + 1)
		.read_to_end(&mut bytes)
		.map_err(io_error)?;
	if bytes.len() as u64 > MAX_BYTES {
		return Err(Error::Corrupt);
	}
	let settings: Settings = serde_json::from_slice(&bytes).map_err(|_| Error::Corrupt)?;
	if settings.len() > MAX_KEYS
		|| settings
			.iter()
			.any(|(key, value)| StorageOp::validate_pair(key, value).is_err())
	{
		return Err(Error::Corrupt);
	}
	Ok(settings)
}

/// 中止要求を処理する。確定後の更新を巻き戻すことはしない。
fn check(cancelled: &AtomicBool) -> Result<(), Error> {
	if cancelled.load(Ordering::Acquire) {
		return Err(Error::Cancelled);
	}
	Ok(())
}

/// 同じディレクトリに全体を書き終えてからファイルを差し替える。
fn save(path: &Path, settings: &Settings, cancelled: &AtomicBool) -> Result<(), Error> {
	if settings.len() > MAX_KEYS {
		return Err(Error::TooLarge);
	}
	let bytes = serde_json::to_vec(settings).map_err(|_| Error::Io)?;
	if bytes.len() as u64 > MAX_BYTES {
		return Err(Error::TooLarge);
	}
	let staging = path.with_extension("pending");
	// 領域ごとのロック取得後なので、残っていれば前回の中断で残った一時ファイル。
	if exists(&staging)? {
		fs::remove_file(&staging).map_err(io_error)?;
	}
	let mut file = File::create_new(&staging).map_err(io_error)?;
	let result = (|| {
		file.write_all(&bytes).map_err(io_error)?;
		file.sync_all().map_err(io_error)?;
		drop(file);
		check(cancelled)?;
		fs::rename(&staging, path).map_err(io_error)
	})();
	if result.is_err() {
		let _ = fs::remove_file(staging);
	}
	result
}

/// スレッド上で一件実行する。読み取りも含めて辞書の状態を毎回確認する。
pub(super) fn execute(
	base: &Path,
	scope: &str,
	op: StorageOp,
	cancelled: &AtomicBool,
) -> StorageResult {
	check(cancelled)?;
	fs::create_dir_all(base).map_err(io_error)?;
	let root = directory(base, "VelixStorage")?;
	let folder = directory(&root, scope)?;
	let _guard = lock(&folder.join("store.lock"))?;
	let path = folder.join(FILE);
	let mut settings = load(&path)?;
	check(cancelled)?;
	match op {
		StorageOp::Get(key) => return Ok(settings.remove(&key)),
		StorageOp::Set(key, value) => {
			if settings.get(&key) == Some(&value) {
				return Ok(None);
			}
			settings.insert(key, value);
		}
		StorageOp::Remove(key) => {
			if settings.remove(&key).is_none() {
				return Ok(None);
			}
		}
	}
	save(&path, &settings, cancelled)?;
	Ok(None)
}

#[cfg(test)]
mod tests {
	use super::*;

	/// 新しいファイルを書き終えた後でも、差し替える前の中止で元ファイルを保つ。
	#[test]
	fn cancelled_before_rename() {
		let temp = tempfile::tempdir().unwrap();
		let path = temp.path().join(FILE);
		fs::write(&path, b"original").unwrap();
		let cancelled = AtomicBool::new(true);
		assert_eq!(
			save(&path, &Settings::new(), &cancelled),
			Err(Error::Cancelled)
		);
		assert_eq!(fs::read(path).unwrap(), b"original");
		assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
	}

	/// ロック中の別プロセスを待ち続けず、解放後には再度取得できる。
	#[test]
	fn reports_contention() {
		let temp = tempfile::tempdir().unwrap();
		let path = temp.path().join("store.lock");
		let owner = lock(&path).unwrap();
		assert!(matches!(lock(&path), Err(Error::Busy)));
		drop(owner);
		assert!(lock(&path).is_ok());
	}
}
