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
			matches!(
				platform,
				Platform::Web | Platform::Macos | Platform::Ios | Platform::Android
			),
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
		let app = CompiledApp { js, resources };
		driver.package(source, &artifact, &staging, &app)?;
		let (size, path) = output.publish()?;
		println!(
			"{} を作成しました（{size} バイト） {}",
			platform.name(),
			path.display()
		);
		Ok(())
	}
}

/// 配布ホストが解釈できるファイルだけを保持する。
pub struct CompiledApp {
	pub js: String,
	pub resources: Vec<u8>,
}

impl CompiledApp {
	/// 画面コードと、スタイル・素材のデータを別のファイルとして保存する。
	pub fn write(&self, root: &Path) -> Result<()> {
		fs::create_dir_all(root)?;
		fs::write(root.join("application.js"), &self.js)?;
		fs::write(root.join("resources.json"), &self.resources)?;
		Ok(())
	}
}
