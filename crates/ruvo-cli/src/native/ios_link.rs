//! アプリが提供する Swift コードのコンパイルにだけ足す、iOS の静的フレームワーク。

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

/// 環境変数から受け取る設定。任意のコンパイラ引数は受け付けない。
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Settings {
	frameworks: Vec<PathBuf>,
	defines: Vec<String>,
	objc: bool,
}

/// アプリ用の swiftc に渡す引数と、ライブラリ、ヘッダーなどの内容を照合する値。
#[derive(Default)]
pub struct Link {
	pub arguments: Vec<String>,
	digests: Vec<String>,
}

/// フレームワーク名と条件コンパイルの名前に使える英数字と下線だけを許す。
fn identifier(name: &str) -> bool {
	!name.is_empty()
		&& name.len() <= 128
		&& !name.as_bytes()[0].is_ascii_digit()
		&& name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

impl Link {
	/// Swift の拡張を持つ iOS アプリだけが読み込む。相対パスの基準はアプリのルート。
	pub fn load(root: &Path) -> Result<Self> {
		let Some(raw) = std::env::var_os("RUVO_IOS_NATIVE_LINK") else {
			return Ok(Self::default());
		};

		Self::parse(
			root,
			raw.to_str().context("RUVO_IOS_NATIVE_LINK must be UTF-8")?,
		)
		.context("Invalid RUVO_IOS_NATIVE_LINK")
	}

	/// シェルを介さずに渡せる引数を組み立て、同じ場所の SDK が更新されたことも検知する。
	fn parse(root: &Path, raw: &str) -> Result<Self> {
		let settings: Settings = serde_json::from_str(raw)?;
		let mut link = Self::default();

		for name in settings.defines {
			ensure!(identifier(&name), "Invalid Swift define");
			link.arguments.extend(["-D".into(), name]);
		}

		if settings.objc {
			link.arguments.extend(["-Xlinker".into(), "-ObjC".into()]);
		}

		for path in settings.frameworks {
			let folder = root
				.join(&path)
				.canonicalize()
				.with_context(|| format!("Cannot locate {}", path.display()))?;
			let name = folder
				.file_stem()
				.and_then(|name| name.to_str())
				.unwrap_or_default();

			ensure!(
				folder.extension().is_some_and(|ext| ext == "framework")
					&& identifier(name)
					&& folder.join(name).is_file(),
				"Expected a .framework directory containing its binary"
			);
			let parent = folder
				.parent()
				.and_then(Path::to_str)
				.context("Invalid framework location")?;

			link.digests.push(crate::cache::fingerprint(&folder)?.1);
			link.arguments
				.extend(["-F".into(), parent.into(), "-framework".into(), name.into()]);
		}

		Ok(link)
	}

	/// 配布用と開発用のキャッシュに同じ引数と内容を反映する。
	pub fn fingerprint(&self, mut feed: impl FnMut(&[u8])) {
		for part in self.arguments.iter().chain(&self.digests) {
			feed(part.as_bytes());
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// 空白を含むパスは分割せず、フレームワークだけを更新したときもキャッシュを変える。
	#[test]
	fn links_only_declared_frameworks() -> Result<()> {
		let root = tempfile::tempdir()?;
		let folder = root.path().join("SDK files/SampleKit.framework");
		let spec = r#"{"defines":["USE_SAMPLE_KIT"],"frameworks":["SDK files/SampleKit.framework"],"objc":true}"#;

		std::fs::create_dir_all(&folder)?;
		std::fs::write(folder.join("SampleKit"), "one")?;
		let first = Link::parse(root.path(), spec)?;

		assert_eq!(
			first.arguments[..5],
			["-D", "USE_SAMPLE_KIT", "-Xlinker", "-ObjC", "-F"]
		);
		assert!(first.arguments[5].ends_with("SDK files"));
		assert_eq!(first.arguments[6..], ["-framework", "SampleKit"]);
		std::fs::write(folder.join("SampleKit"), "two")?;
		assert_ne!(first.digests, Link::parse(root.path(), spec)?.digests);
		assert!(Link::parse(root.path(), r#"{"defines":["-o"]}"#).is_err());
		assert!(Link::parse(root.path(), r#"{"flags":["-o"]}"#).is_err());
		Ok(())
	}
}
