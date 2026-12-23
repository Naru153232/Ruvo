//! プラットフォームごとの「準備・起動・接続」。監視・変換・送信は共通 (`dev.rs`)。
//!
//! iOS、Android、Web を足すときは、[`Driver`] を実装して [`Platform::driver`] に登録する。

use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};

use anyhow::{Context, Result, bail};
use velix_protocol::{DEV_URL_ENV, TOKEN_ENV};

use crate::cache::{Build, Toolchain};

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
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

pub trait Driver {
    /// エンジンのどのクレートを、どの target 向けに作るか。
    fn build(&self, toolchain: &Toolchain) -> Build;
    /// キャッシュ済みの成果物を起動し、開発サーバーにつながせる。
    fn launch(&self, artifact: &Path, url: &str, token: &str) -> Result<Box<dyn App>>;
}

/// 起動したアプリ。drop すると終了させる。
pub trait App {
    /// 終了していれば、その結果。
    fn exited(&mut self) -> Result<Option<ExitStatus>>;
}

impl Platform {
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

    pub fn driver(self) -> Result<Box<dyn Driver>> {
        let shell = |package| {
            Box::new(Desktop {
                platform: self.name(),
                package,
            })
        };
        match self {
            Platform::Macos if cfg!(target_os = "macos") => Ok(shell("velix-shell-macos")),
            Platform::Macos => bail!("macos は macOS 上でのみ実行できます"),
            Platform::Headless => Ok(shell("velix-shell-headless")),
            _ => bail!(
                "{} はまだ対応していません。今使えるのは macos と headless（画面なし）です",
                self.name()
            ),
        }
    }
}

/// このマシンで普通に動かすプラットフォーム。
pub fn host_platform() -> Result<Platform> {
    if cfg!(target_os = "macos") {
        Ok(Platform::Macos)
    } else {
        bail!(
            "このOSの画面表示はまだ対応していません。プラットフォームを指定してください（例: headless）"
        )
    }
}

/// このマシンのプロセスとして動かすもの。接続先は環境変数で渡す。
struct Desktop {
    platform: &'static str,
    package: &'static str,
}

impl Driver for Desktop {
    fn build(&self, toolchain: &Toolchain) -> Build {
        Build {
            platform: self.platform,
            package: self.package,
            target: toolchain.target.clone(),
        }
    }

    fn launch(&self, artifact: &Path, url: &str, token: &str) -> Result<Box<dyn App>> {
        let child = Command::new(artifact)
            .env(DEV_URL_ENV, url)
            .env(TOKEN_ENV, token)
            .stdin(Stdio::null())
            .spawn()
            .with_context(|| format!("{} を起動できません", artifact.display()))?;
        Ok(Box::new(Process(child)))
    }
}

struct Process(Child);

impl App for Process {
    fn exited(&mut self) -> Result<Option<ExitStatus>> {
        Ok(self.0.try_wait()?)
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
