//! プロジェクトの変更監視。短い間の連続した保存は1回にまとめる。

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use notify::{EventKind, RecursiveMode, Watcher};

/// 最後のイベントからこれだけ静かになったら、まとめて1回分にする。
const QUIET: Duration = Duration::from_millis(4);
/// 書き込みが続いても、最初のイベントからこれ以上は待たない。
const MAX_WAIT: Duration = Duration::from_millis(300);
/// Compiler が読むファイル。スクリプトとスタイル、画像、フォント、音声、動画、ネイティブコードの順。
const EXTENSIONS: [&str; 33] = [
	"ts", "tsx", "js", "jsx", "mjs", "cjs", "css", "json", "png", "jpg", "jpeg", "webp", "gif",
	"svg", "ttf", "otf", "ttc", "woff", "woff2", "mp3", "m4a", "aac", "wav", "mp4", "swift",
	"java", "kt", "jar", "cpp", "cc", "cxx", "h", "hpp",
];
const IGNORED_DIRS: [&str; 3] = ["node_modules", "target", "dist"];

/// 監視中のプロジェクト。
pub struct Changes {
	_watcher: notify::RecommendedWatcher,
	rx: Receiver<PathBuf>,
	pending: BTreeSet<PathBuf>,
	first: Instant,
	last: Instant,
}

impl Changes {
	/// ディレクトリ以下の監視を始める。
	pub fn watch(root: &Path) -> Result<Self> {
		let (tx, rx) = mpsc::channel();
		let base = root.to_path_buf();
		let mut watcher =
			notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
				let Ok(event) = event else { return };

				if matches!(event.kind, EventKind::Access(_)) {
					return;
				}

				for path in event.paths {
					if is_source(&base, &path) {
						let _ = tx.send(path);
					}
				}
			})
			.context("Cannot start file watching")?;

		watcher
			.watch(root, RecursiveMode::Recursive)
			.with_context(|| format!("Cannot watch {}", root.display()))?;
		let now = Instant::now();

		Ok(Self {
			_watcher: watcher,
			rx,
			pending: BTreeSet::new(),
			first: now,
			last: now,
		})
	}

	/// 最大 `timeout` だけ待ち、まとまった変更があれば返す。
	pub fn poll(&mut self, timeout: Duration) -> Result<Option<Vec<PathBuf>>> {
		let until = Instant::now() + timeout;

		loop {
			// 次の定期確認よりも保存の集約期限が早ければ、期限に合わせて起こす。
			let deadline = if self.pending.is_empty() {
				until
			} else {
				until.min(self.last + QUIET).min(self.first + MAX_WAIT)
			};
			let now = Instant::now();

			if now >= deadline && !timeout.is_zero() {
				break;
			}

			match self
				.rx
				.recv_timeout(deadline.saturating_duration_since(now))
			{
				Ok(path) => {
					let now = Instant::now();

					if self.pending.is_empty() {
						self.first = now;
					}

					self.last = now;
					self.pending.insert(path);
				}
				Err(RecvTimeoutError::Timeout) => break,
				Err(RecvTimeoutError::Disconnected) => anyhow::bail!("File watching stopped"),
			}
		}

		let due = !self.pending.is_empty()
			&& (self.last.elapsed() >= QUIET || self.first.elapsed() >= MAX_WAIT);

		Ok(due.then(|| std::mem::take(&mut self.pending).into_iter().collect()))
	}
}

/// 変換に渡すべきファイルか。削除されたファイルにも使うので、中身は見ない。
fn is_source(root: &Path, path: &Path) -> bool {
	let Ok(rel) = path.strip_prefix(root) else {
		return false;
	};

	// FSEvents は監視開始時にルート自体の変更も通知する。全ファイルの再変換を避ける。
	if rel.as_os_str().is_empty() {
		return false;
	}

	// 公開設定の変更は、dev を起動し直すように知らせる。
	if rel == Path::new(".env") || rel == Path::new(".env.local") {
		return true;
	}

	let ignored = rel.components().any(|c| {
		let name = c.as_os_str().to_string_lossy();

		name.starts_with('.') || IGNORED_DIRS.contains(&name.as_ref())
	});

	if ignored {
		return false;
	}

	match path.extension().and_then(|e| e.to_str()) {
		// Compiler と同じく、大文字の拡張子も受け付ける。
		Some(ext) => EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()),
		// 拡張子がないのはディレクトリの移動や削除かもしれない。
		None => path.is_dir() || !path.exists(),
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::fs;

	/// 対象外のファイルは通知しない。
	#[test]
	fn filters_non_sources() {
		let root = Path::new("/p");

		assert!(!is_source(root, root));

		for ok in [
			"src/App.tsx",
			"src/a.css",
			"a.ts",
			"a.png",
			"a.SVG",
			"f.otf",
		] {
			assert!(is_source(root, &root.join(ok)), "{ok}");
		}

		for ng in [
			"node_modules/x/i.js",
			".git/a.ts",
			"target/a.ts",
			"src/.App.tsx.swp",
			"a.md",
			"src/App.tsx~",
		] {
			assert!(!is_source(root, &root.join(ng)), "{ng}");
		}
	}

	/// 連続した保存はまとめ、削除も通知する。
	#[test]
	fn batches_saves_and_reports_deletes() {
		let dir = tempfile::tempdir().unwrap();
		let root = dir.path().canonicalize().unwrap();
		let mut changes = Changes::watch(&root).unwrap();
		let next = |changes: &mut Changes| {
			let start = Instant::now();

			while start.elapsed() < Duration::from_secs(5) {
				if let Some(batch) = changes.poll(Duration::from_millis(10)).unwrap() {
					return batch;
				}
			}

			panic!("no change");
		};

		fs::write(root.join("a.tsx"), "1").unwrap();
		fs::write(root.join("b.css"), "2").unwrap();
		assert_eq!(next(&mut changes), [root.join("a.tsx"), root.join("b.css")]);

		fs::remove_file(root.join("a.tsx")).unwrap();
		assert_eq!(next(&mut changes), [root.join("a.tsx")]);
	}
}
