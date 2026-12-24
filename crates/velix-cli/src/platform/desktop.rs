//! このマシンのプロセスとして動かすプラットフォーム。接続先は環境変数で渡す。

use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};

use anyhow::{Context, Result};
use velix_protocol::{DEV_URL_ENV, TOKEN_ENV};

use super::{App, Driver, LaunchOptions};
use crate::cache::{Build, Toolchain};

/// 実行ファイル1つで動くもの。
pub struct Desktop {
	platform: &'static str,
	package: &'static str,
}

impl Desktop {
	/// パッケージ名は実行ファイル名と同じにする。
	pub fn new(platform: &'static str, package: &'static str) -> Self {
		Self { platform, package }
	}
}

impl Driver for Desktop {
	/// このマシン向けに作る。
	fn build(&self, toolchain: &Toolchain) -> Result<Build> {
		Ok(Build {
			optimize: None,
			features: Default::default(),
			platform: self.platform,
			package: self.package,
			target: toolchain.target.clone(),
			env: Vec::new(),
		})
	}

	/// macOS はアプリとして、それ以外は実行ファイルとして保存する。
	fn collect(&self, source: &Path, release_dir: &Path) -> Result<PathBuf> {
		if self.platform == "macos" {
			return super::apple::bundle(source, release_dir, self.package);
		}

		let name = format!("{}{}", self.package, std::env::consts::EXE_SUFFIX);

		Ok(release_dir.join(name))
	}

	/// 開発接続のないホストと、型検査済みのアプリをまとめる。
	fn package(
		&self,
		source: &Path,
		artifact: &Path,
		staging: &Path,
		app: &crate::package::CompiledApp,
	) -> Result<()> {
		anyhow::ensure!(
			self.platform == "macos",
			"この環境の配布には対応していません"
		);
		super::apple::package(source, artifact, staging, app, true)
	}

	/// 子プロセスとして起動する。環境変数は引き継ぐ。
	fn launch(
		&self,
		artifact: &Path,
		url: &str,
		token: &str,
		options: &LaunchOptions,
	) -> Result<Box<dyn App>> {
		let executable = if self.platform == "macos" {
			artifact.join("Contents/MacOS").join(self.package)
		} else {
			artifact.to_path_buf()
		};
		let child = Command::new(executable)
			.env(DEV_URL_ENV, url)
			.env(TOKEN_ENV, token)
			.env(velix_protocol::STORAGE_SCOPE_ENV, &options.storage_scope)
			.stdin(Stdio::null())
			.spawn()
			.with_context(|| format!("{} を起動できません", artifact.display()))?;

		Ok(Box::new(Process(child)))
	}
}

/// 起動した子プロセス。
struct Process(Child);

impl App for Process {
	/// 終了を待たずに確認する。
	fn exited(&mut self) -> Result<Option<ExitStatus>> {
		Ok(self.0.try_wait()?)
	}
}

impl Drop for Process {
	/// dev が終わるときにアプリも終わらせる。
	fn drop(&mut self) {
		let _ = self.0.kill();
		let _ = self.0.wait();
	}
}
