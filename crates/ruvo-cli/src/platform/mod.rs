//! プラットフォームごとの「準備・起動・接続」。監視・変換・送信は共通 (`dev.rs`)。
//!
//! 主な機能
//! - `ruvo dev <platform>` の指定と、対応状況
//! - iOS、Android などを足すときに実装する [`Driver`]

mod android;
mod apple;
mod apple_assets;
mod apple_native;
mod apple_widgets;
mod desktop;
mod http;
mod ios;
mod ios_release;
mod permissions;
mod web;

use std::path::{Path, PathBuf};
use std::process::ExitStatus;

use anyhow::{Result, bail};

use crate::cache::{Build, Toolchain};
use crate::signing::Release;

/// `ruvo dev <platform>` の指定。
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
	Ios,
	Android,
	Macos,
	Windows,
	Linux,
	Web,
	/// 画面なし（動作確認用）。
	Headless,
}

/// 起動のときの指定。使わないプラットフォームは無視する。
#[derive(Debug, Clone, Default, clap::Args)]
pub struct LaunchOptions {
	/// iOS のシミュレーター名・UDID または Android の AVD 名・エミュレーターの ID
	#[arg(long)]
	pub device: Option<String>,
	/// 前回 `--device` で選んだ端末。対象の名前ごとに持つ。
	#[arg(skip)]
	pub previous_devices: std::collections::BTreeMap<String, String>,
	/// web: 配信するポート（省略時は空いているポート）
	#[arg(long, default_value_t = 0)]
	pub port: u16,
	/// Web のブラウザや iOS のシミュレーター画面を開かずに起動する
	#[arg(long)]
	pub no_open: bool,
	/// 設定でブラウザだけの自動起動を止める。
	#[arg(skip)]
	pub skip_browser: bool,
	/// CLI がプロジェクトの実体の場所から決めるストレージ用の領域名。
	#[arg(skip)]
	pub storage_scope: String,
	/// web: 開くブラウザ（chrome、safari、firefox、edge）
	#[arg(long, value_parser = ["chrome", "safari", "firefox", "edge"])]
	pub browser: Option<String>,
}

/// プラットフォームごとの準備と起動。
pub trait Driver {
	/// エンジンのどのクレートを、どの target 向けに作るか。
	fn build(&self, toolchain: &Toolchain) -> Result<Build>;
	/// cargo の出力先 `release_dir` から、キャッシュする成果物を組み立てる。
	fn collect(&self, source: &Path, release_dir: &Path) -> Result<PathBuf>;
	/// 配布用の本体を収集する。アプリ固有のファイルはキャッシュに保存しない。
	fn collect_packaged(
		&self,
		source: &Path,
		release_dir: &Path,
		_features: ruvo_compiler::NativeFeatures,
	) -> Result<PathBuf> {
		self.collect(source, release_dir)
	}
	/// 配布用本体のコピーにアプリを同梱し、必要な場合は署名する。
	fn package(
		&self,
		_source: &Path,
		_artifact: &Path,
		_staging: &Path,
		_app: &crate::package::CompiledApp,
	) -> Result<()> {
		bail!("この環境の配布には対応していません")
	}
	/// アプリのネイティブコードを入れた開発用の成果物を作る。
	///
	/// 使わないアプリと、対応しない環境では None を返し、共用の成果物をそのまま起動する。
	fn develop(
		&self,
		_source: &Path,
		_artifact: &Path,
		_code: &crate::native::NativeCode,
	) -> Result<Option<PathBuf>> {
		Ok(None)
	}
	/// キャッシュ済みの成果物を起動し、開発サーバーにつながせる。
	fn launch(
		&self,
		artifact: &Path,
		url: &str,
		token: &str,
		options: &LaunchOptions,
	) -> Result<Box<dyn App>>;
}

/// 起動したアプリ。drop すると終了させる。
pub trait App {
	/// 終了していれば、その結果。終了が分からないもの（ブラウザ）は常に None。
	fn exited(&mut self) -> Result<Option<ExitStatus>>;
}

impl Platform {
	/// コマンドと protocol で使う名前。
	pub fn name(self) -> &'static str {
		match self {
			Platform::Ios => "ios",
			Platform::Android => "android",
			Platform::Macos => "macos",
			Platform::Windows => "windows",
			Platform::Linux => "linux",
			Platform::Web => "web",
			Platform::Headless => "headless",
		}
	}

	/// この PC の OS で作れる対象かを調べる。時間のかかる処理より前に呼ぶ。
	pub fn check_host(self) -> Result<()> {
		self.check_os(std::env::consts::OS)
	}

	/// OS の名前を受け取り、ほかの OS での結果もテストできるようにする。
	fn check_os(self, os: &str) -> Result<()> {
		match self {
			Platform::Ios if os != "macos" => bail!(
				"iOS アプリの起動とビルドには、Xcode を入れた Mac が必要です。Mac で実行してください"
			),
			Platform::Macos if os != "macos" => bail!(
				"macOS アプリの起動とビルドには、Xcode を入れた Mac が必要です。Mac で実行してください"
			),
			Platform::Linux if os != "linux" => bail!("linux は Linux 上でのみ実行できます"),
			Platform::Windows if os != "windows" => {
				bail!("windows は Windows 上でのみ実行できます")
			}
			_ => Ok(()),
		}
	}

	/// 対応していればドライバーを返す。
	pub fn driver(self, options: Option<&LaunchOptions>) -> Result<Box<dyn Driver>> {
		let desktop = |package| Box::new(desktop::Desktop::new(self.name(), package));

		self.check_host()?;

		match self {
			Platform::Macos => Ok(desktop("ruvo-shell-macos")),
			Platform::Linux => Ok(desktop("ruvo-shell-linux")),
			Platform::Windows => Ok(desktop("ruvo-shell-windows")),
			Platform::Headless => Ok(desktop("ruvo-shell-headless")),
			Platform::Web => Ok(Box::new(web::Web)),
			Platform::Android => Ok(Box::new(android::Android::new(options)?)),
			Platform::Ios => Ok(Box::new(ios::Ios { release: None })),
		}
	}

	/// ストア向けのドライバー。端末の起動はしない。
	pub fn release_driver(self, release: &Release) -> Result<Box<dyn Driver>> {
		self.check_host()?;

		match release {
			Release::Android(release) => Ok(Box::new(android::Android::release(release.clone())?)),
			Release::Ios(release) => Ok(Box::new(ios::Ios {
				release: Some(release.clone()),
			})),
		}
	}
}

/// このマシンで普通に動かすプラットフォーム。
pub fn host_platform() -> Platform {
	if cfg!(target_os = "macos") {
		Platform::Macos
	} else {
		Platform::Web
	}
}

#[cfg(test)]
mod tests {
	use super::Platform;

	/// Apple の対象は Mac 以外で止まり、Mac と Xcode が要ることを伝える。
	#[test]
	fn apple_targets_need_a_mac() {
		for platform in [Platform::Ios, Platform::Macos] {
			assert!(platform.check_os("macos").is_ok());

			for os in ["windows", "linux"] {
				let error = platform.check_os(os).unwrap_err().to_string();

				assert!(error.contains("Xcode を入れた Mac が必要です"), "{error}");
			}
		}
	}

	/// Android と Web は、どの OS でも選べる。
	#[test]
	fn portable_targets_work_on_every_os() {
		for platform in [Platform::Android, Platform::Web, Platform::Headless] {
			for os in ["macos", "windows", "linux"] {
				assert!(platform.check_os(os).is_ok());
			}
		}
	}
}
