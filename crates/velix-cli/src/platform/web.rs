//! Web。wasm と静的ファイルを配信し、ブラウザを開く。
//!
//! 接続先とトークンは URL のフラグメントで渡す（HTTP の要求には含まれない）。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

use anyhow::{Context, Result};

use super::{App, Driver, LaunchOptions, http};
use crate::cache::{Build, Toolchain};

const PACKAGE: &str = "velix-shell-web";
const TARGET: &str = "wasm32-unknown-unknown";
const WASM: &str = "velix-shell-web.wasm";

/// ブラウザで動かす。
pub struct Web;

impl Driver for Web {
	/// ホストの rustc で wasm 向けに作る。
	fn build(&self, _toolchain: &Toolchain) -> Result<Build> {
		Ok(Build {
			platform: "web",
			package: PACKAGE,
			target: TARGET.to_string(),
			env: Vec::new(),
		})
	}

	/// `crates/velix-shell-web/web/` と wasm を1つのディレクトリにする。
	fn collect(&self, source: &Path, release_dir: &Path) -> Result<PathBuf> {
		let out = release_dir.join("velix-web");
		let _ = fs::remove_dir_all(&out);
		copy_dir(&source.join("crates").join(PACKAGE).join("web"), &out)?;
		// bin と cdylib では出力名が違う。
		let wasm = [WASM, "velix_shell_web.wasm"]
			.into_iter()
			.map(|name| release_dir.join(name))
			.find(|path| path.is_file())
			.context("ビルドした wasm がありません")?;
		fs::copy(wasm, out.join(WASM))?;
		Ok(out)
	}

	/// 配信を始めて、ブラウザを開く。
	fn launch(
		&self,
		artifact: &Path,
		url: &str,
		token: &str,
		options: &LaunchOptions,
	) -> Result<Box<dyn App>> {
		let address = http::serve(artifact.to_path_buf(), options.port)?;
		let page = format!("http://{address}/#url={}&token={token}", encode(url));
		// URL はトークンを含むので、手で開く必要があるときだけ表示する。
		if options.no_open {
			eprintln!("ブラウザで開いてください: {page}");
		} else if let Err(error) = open(&page, options.browser.as_deref()) {
			eprintln!("ブラウザを開けません（{error:#}）。手で開いてください: {page}");
		} else {
			eprintln!("ブラウザを開きました: http://{address}/");
		}
		Ok(Box::new(Browser))
	}
}

/// ブラウザは終了を検知できない。閉じても開き直せば全件が届く。
struct Browser;

impl App for Browser {
	/// 常に動いているとみなす。
	fn exited(&mut self) -> Result<Option<ExitStatus>> {
		Ok(None)
	}
}

/// ディレクトリの中身をコピーする。
fn copy_dir(from: &Path, to: &Path) -> Result<()> {
	fs::create_dir_all(to)?;
	for entry in fs::read_dir(from).with_context(|| format!("{} がありません", from.display()))?
	{
		let entry = entry?;
		if entry.file_type()?.is_dir() {
			copy_dir(&entry.path(), &to.join(entry.file_name()))?;
		} else {
			fs::copy(entry.path(), to.join(entry.file_name()))?;
		}
	}
	Ok(())
}

/// URL の値として安全な形にする（encodeURIComponent 相当）。
fn encode(value: &str) -> String {
	value
		.bytes()
		.map(|b| match b {
			b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
				(b as char).to_string()
			}
			_ => format!("%{b:02X}"),
		})
		.collect()
}

/// OS の方法でブラウザを開く。
fn open(url: &str, browser: Option<&str>) -> Result<()> {
	let mut command;
	if cfg!(target_os = "macos") {
		command = Command::new("open");
		if let Some(name) = browser {
			command.args(["-a", app_name(name)]);
		}
		command.arg(url);
	} else if cfg!(windows) {
		if let Some(name) = browser {
			command = Command::new("cmd");
			command.args(["/c", "start", "", name, &url.replace('&', "^&")]);
		} else {
			command = Command::new("rundll32");
			command.args(["url.dll,FileProtocolHandler", url]);
		}
	} else {
		command = Command::new(match browser {
			Some("chrome") => "google-chrome",
			Some("edge") => "microsoft-edge",
			Some(name) => name,
			None => "xdg-open",
		});
		command.arg(url);
	}
	let mut child = command
		.stdout(Stdio::null())
		.stderr(Stdio::null())
		.spawn()?;
	// 終了を回収するだけ。ブラウザ本体が起動し続けても dev は止めない。
	std::thread::spawn(move || child.wait());
	Ok(())
}

/// macOS のアプリ名。
fn app_name(browser: &str) -> &str {
	match browser {
		"chrome" => "Google Chrome",
		"safari" => "Safari",
		"firefox" => "Firefox",
		"edge" => "Microsoft Edge",
		other => other,
	}
}
