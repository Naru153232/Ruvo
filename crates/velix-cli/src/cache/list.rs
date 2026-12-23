//! 保存したエンジンの一覧を読み出し、必要なときだけ内容を照合する。

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use anyhow::{Result, ensure};
use serde::Deserialize;

use super::{PROFILE, fingerprint, integrity};
use crate::platform::Platform;

#[derive(Deserialize)]
struct Manifest {
	artifact: String,
	size: u64,
	sha256: String,
	target: String,
	profile: String,
}

impl Manifest {
	/// マニフェストの記録と実物を照合する。直接の子以外は対象に含めない。
	fn read(dir: &Path, verify: bool) -> Result<Self> {
		let file = dir.join("manifest.json");
		let metadata = file.symlink_metadata()?;
		ensure!(
			metadata.is_file() && metadata.len() <= 8192,
			"マニフェストが不正です"
		);
		let item: Self = serde_json::from_slice(&fs::read(file)?)?;
		let Some(path) = integrity::child(dir, &item.artifact) else {
			anyhow::bail!("成果物の名前が不正です");
		};
		let meta = path.symlink_metadata()?;
		ensure!(
			(meta.is_dir() || meta.is_file()) && item.profile == PROFILE,
			"成果物が不正です"
		);
		if verify {
			let (size, digest) = fingerprint(&path)?;
			ensure!(
				size == item.size && digest == item.sha256,
				"成果物の内容が変わっています"
			);
		}
		Ok(item)
	}
}

/// 既知のプラットフォームのハッシュ形式のディレクトリだけを検査する。
pub fn list(home: &Path, only: Option<Platform>, verify: bool, json: bool) -> Result<()> {
	let base = home.join("engines");
	let mut entries = Vec::new();
	let mut bytes = 0;
	let mut failures = 0;
	for platform in [
		"android", "headless", "ios", "linux", "macos", "web", "windows",
	] {
		if only.is_some_and(|p| p.name() != platform) {
			continue;
		}
		let dir = base.join(platform);
		match dir.symlink_metadata() {
			Err(e) if e.kind() == ErrorKind::NotFound => continue,
			result => ensure!(
				result?.is_dir(),
				"{} はディレクトリではありません",
				dir.display()
			),
		}
		let mut folders = fs::read_dir(dir)?.collect::<std::io::Result<Vec<_>>>()?;
		folders.sort_by_key(|f| f.file_name());
		for folder in folders {
			let key = folder.file_name();
			let key = key.to_string_lossy();
			if key.len() != 32
				|| !key.bytes().all(|c| c.is_ascii_hexdigit())
				|| !folder.file_type()?.is_dir()
			{
				continue;
			}
			let entry = match Manifest::read(&folder.path(), verify) {
				Ok(item) => {
					bytes += item.size;
					if !json {
						println!(
							"{platform:<9} {key}  {:>10}  {}  {}",
							item.size, item.artifact, item.target
						);
					}
					serde_json::json!({ "platform": platform, "key": key, "bytes": item.size,
						"target": item.target, "artifact": item.artifact })
				}
				Err(error) => {
					failures += 1;
					if !json {
						eprintln!("{platform} {key}  {error}");
					}
					serde_json::json!({ "platform": platform, "key": key, "error": error.to_string() })
				}
			};
			entries.push(entry);
		}
	}
	if json {
		println!(
			"{}",
			serde_json::json!({ "path": base, "bytes": bytes, "entries": entries, "errors": failures })
		);
	} else {
		println!(
			"{} • {} 件、計 {bytes} バイト、異常 {failures} 件",
			base.display(),
			entries.len()
		);
	}
	ensure!(
		failures == 0,
		"破損したキャッシュがあります。対象の setup または build を再実行してください"
	);
	Ok(())
}
