//! 保存先を使っている間は共有ロックを保ち、明示的な整理だけが排他ロックを取る。

use std::fs::{self, File};
use std::io::ErrorKind;
use std::path::Path;

use anyhow::{Context, Result, ensure};

/// リンクをたどって別の領域を数えたり消したりしない。存在しない場所は空として扱う。
pub(super) fn directory(path: &Path) -> Result<bool> {
	match path.symlink_metadata() {
		Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
		result => ensure!(
			result?.is_dir(),
			"通常のフォルダが必要です {}",
			path.display()
		),
	}

	Ok(true)
}

/// Unix では保存先そのものをロックし、読み取り専用のキャッシュでも使えるようにする。
#[cfg(unix)]
fn handle(base: &Path) -> Result<File> {
	Ok(File::open(base)?)
}

/// ほかの環境では直下の通常ファイルを使う。ロック用のファイルは整理対象に含めない。
#[cfg(not(unix))]
fn handle(base: &Path) -> Result<File> {
	let path = base.join(".velix-cache-lock");

	if let Ok(meta) = path.symlink_metadata() {
		ensure!(meta.is_file(), "キャッシュのロックファイルが不正です");
	}

	Ok(File::options()
		.read(true)
		.write(true)
		.create(true)
		.truncate(false)
		.open(path)?)
}

/// 読み込みと整理が競合したら待ち続けず、そのコマンドの開始前に理由を示す。
pub(super) fn lock(base: &Path, exclusive: bool) -> Result<File> {
	ensure!(directory(base)?, "キャッシュの保存先がありません");
	let file = handle(base)?;

	if exclusive {
		file.try_lock()
			.context("キャッシュを使用中です。利用中の Velix を終了してから整理してください")?;
	} else {
		file.try_lock_shared()
			.context("キャッシュを整理中です。完了後に再試行してください")?;
	}

	Ok(file)
}

/// 起動、検査、梱包の終わりまで呼び出し元がハンドルを持つ。複数の利用者は共存できる。
pub(crate) fn active(home: &Path) -> Result<File> {
	let base = home.join("engines");

	fs::create_dir_all(&base)?;
	lock(&base, false)
}
