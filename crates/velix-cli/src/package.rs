//! 型検査したアプリとオフライン用ホストを組み合わせ、完成したディレクトリだけを公開する。

mod output;

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Result, ensure};
use velix_protocol::Resources;

use crate::cache::{self, Setup, Toolchain};
use crate::config::Config;
use crate::platform::Platform;
use crate::project;

/// 1 回のビルドでユーザーが指定した条件。
pub struct Request {
	pub platform: Platform,
	pub root: PathBuf,
	pub entry: String,
	pub out_dir: Option<PathBuf>,
	pub config: Config,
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
		let build = self.config.build;
		let js = files.bundle_with_options(build.tree_shaking, build.minify)?;
		let output = output::Output::new(&root, &relative)?;
		let driver = platform.driver(None)?;
		let artifact = match cache::prepare(
			home,
			source,
			toolchain,
			driver.as_ref(),
			Some(build.optimize),
		)? {
			Setup::Cached(path) | Setup::Built(path) => path,
		};
		let resources = serde_json::to_vec(&Resources {
			styles: files.styles,
			assets: files.assets,
		})?;
		let staging = output.staging();
		let app = CompiledApp {
			js,
			resources,
			name: &self.config.name,
			version: &self.config.version,
			identifier: self.config.identifier(platform),
		};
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
pub struct CompiledApp<'a> {
	pub name: &'a str,
	pub version: &'a str,
	pub identifier: &'a str,
	pub js: String,
	pub resources: Vec<u8>,
}

impl CompiledApp<'_> {
	/// アプリ名を HTML と XML のテキストや属性に埋め込めるようにする。
	pub fn escaped_name(&self) -> String {
		self.name
			.replace('&', "&amp;")
			.replace('<', "&lt;")
			.replace('>', "&gt;")
			.replace('"', "&quot;")
			.replace('\'', "&apos;")
	}

	/// 画面コードと、スタイル・素材のデータを別のファイルとして保存する。
	pub fn write(&self, root: &Path) -> Result<()> {
		fs::create_dir_all(root)?;
		fs::write(root.join("application.js"), &self.js)?;
		fs::write(root.join("resources.json"), &self.resources)?;
		Ok(())
	}
}

/// ローカルで生成できる形式か確認する。署名・実機向け処理を伴う配布形式と区別する。
pub fn check_format(platform: Platform, format: Option<&str>) -> Result<()> {
	let Some(format) = format else { return Ok(()) };
	let valid = match platform {
		Platform::Android => "apk",
		Platform::Ios | Platform::Macos => "app",
		Platform::Web => "html",
		_ => anyhow::bail!("{} には配布ホストがありません", platform.name()),
	};
	ensure!(
		format == valid,
		"{} のローカルビルドには --format {valid} を使用してください。ストア向けの AAB・IPA と配布証明書による署名は未対応です",
		platform.name()
	);
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;

	/// 拡張子だけ変えてストア用の成果物と誤認させない。
	#[test]
	fn reject_mismatched_formats() {
		assert!(check_format(Platform::Android, Some("apk")).is_ok());
		assert!(check_format(Platform::Android, Some("aab")).is_err());
		assert!(check_format(Platform::Ios, Some("ipa")).is_err());
		assert!(check_format(Platform::Web, Some("apk")).is_err());
	}

	/// タイトルや属性の途中に記号があっても別の要素を作らない。
	#[test]
	fn name_is_plain_text() {
		let app = CompiledApp {
			js: String::new(),
			resources: Vec::new(),
			name: "A & B <名前> \"' ",
			version: "1.0.0",
			identifier: "com.example.app",
		};
		assert_eq!(app.escaped_name(), "A &amp; B &lt;名前&gt; &quot;&apos; ");
	}
}
