//! 型検査したアプリとオフライン用ホストを組み合わせ、完成したディレクトリだけを公開する。

mod output;

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Result, ensure};
use velix_protocol::Resources;

use crate::cache::{self, Optimization, Setup, Toolchain};
use crate::platform::Platform;
use crate::project;

/// 1 回のビルドでユーザーが指定した条件。
pub struct Request {
	pub platform: Platform,
	pub root: PathBuf,
	pub entry: String,
	pub out_dir: Option<PathBuf>,
	pub optimize: Optimization,
}

impl Request {
	/// アプリの再ビルドに Rust の再コンパイルを必要としないように本体を再利用する。
	pub fn build(&self, source: &Path, home: &Path, toolchain: &Toolchain) -> Result<()> {
		let platform = self.platform;
		ensure!(
			platform == Platform::Web,
			"{} の配布ビルドにはまだ対応していません",
			platform.name()
		);
		let root = self.root.canonicalize()?;
		let relative = self
			.out_dir
			.clone()
			.unwrap_or_else(|| Path::new("dist").join(platform.name()));
		let files = project::checked(&root, source, &self.entry)?;
		let output = output::Output::new(&root, &relative)?;
		let driver = platform.driver(None)?;
		let artifact = match cache::prepare(
			home,
			source,
			toolchain,
			driver.as_ref(),
			Some(self.optimize),
		)? {
			Setup::Cached(path) | Setup::Built(path) => path,
		};
		let js = files.bundle()?;
		let resources = serde_json::to_vec(&Resources {
			styles: files.styles,
			assets: files.assets,
		})?;
		let staging = output.staging();
		cache::copy_artifact(&artifact, &staging)?;
		fs::write(staging.join("application.js"), js)?;
		fs::write(staging.join("resources.json"), resources)?;
		let (size, path) = output.publish()?;
		println!(
			"{} を作成しました（{size} バイト） {}",
			platform.name(),
			path.display()
		);
		Ok(())
	}
}
