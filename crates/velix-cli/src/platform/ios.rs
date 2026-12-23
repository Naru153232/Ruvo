//! iOS シミュレーター。`.app` を組み立て、`xcrun simctl` で起動する。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};

use anyhow::{Context, Result, bail};
use serde_json::Value;
use velix_protocol::{DEV_URL_ENV, TOKEN_ENV};

use super::{App, Driver, LaunchOptions};
use crate::cache::{Build, Toolchain};

const PACKAGE: &str = "velix-shell-ios";
const BUNDLE_ID: &str = "dev.velix.shell";
const DEPLOYMENT_TARGET: &str = "15.0";

/// シミュレーターで動かす。実機は未対応。
pub struct Ios;

impl Driver for Ios {
	/// このマシンの CPU に合うシミュレーター向けに作る。SDK が変われば作り直す。
	fn build(&self, toolchain: &Toolchain) -> Result<Build> {
		let target = if toolchain.target.starts_with("aarch64") {
			"aarch64-apple-ios-sim"
		} else {
			"x86_64-apple-ios"
		};
		let sdk = output(&["--sdk", "iphonesimulator", "--show-sdk-version"])?;
		Ok(Build {
			platform: "ios",
			package: PACKAGE,
			target: target.to_string(),
			env: vec![
				("IPHONEOS_DEPLOYMENT_TARGET", DEPLOYMENT_TARGET.to_string()),
				("VELIX_IOS_SDK", sdk.trim().to_string()),
			],
		})
	}

	/// 実行ファイルと Info.plist を `Velix.app` にまとめ、アドホック署名する。
	fn collect(&self, source: &Path, release_dir: &Path) -> Result<PathBuf> {
		let app = release_dir.join("Velix.app");
		let _ = fs::remove_dir_all(&app);
		fs::create_dir_all(&app)?;
		fs::copy(release_dir.join(PACKAGE), app.join(PACKAGE))
			.context("ビルドした実行ファイルがありません")?;
		let plist = source.join("crates").join(PACKAGE).join("Info.plist");
		fs::copy(&plist, app.join("Info.plist"))
			.with_context(|| format!("{} がありません", plist.display()))?;
		let status = Command::new("codesign")
			.args(["--force", "--sign", "-"])
			.arg(&app)
			.status()
			.context("codesign を実行できません")?;
		if !status.success() {
			bail!("codesign が失敗しました");
		}
		Ok(app)
	}

	/// シミュレーターを起動し、インストールしてアプリを開く。
	fn launch(
		&self,
		artifact: &Path,
		url: &str,
		token: &str,
		options: &LaunchOptions,
	) -> Result<Box<dyn App>> {
		let list = output(&["simctl", "list", "devices", "available", "--json"])?;
		let udid = pick_device(&serde_json::from_str(&list)?, options.device.as_deref())?;
		// 起動していなければ起動して、使えるようになるまで待つ。
		output(&["simctl", "bootstatus", &udid, "-b"])?;
		let _ = Command::new("open").args(["-a", "Simulator"]).status();
		let app = artifact
			.to_str()
			.context("キャッシュのパスが UTF-8 ではありません")?;
		output(&["simctl", "install", &udid, app])?;

		// --console-pty はアプリが終わるまで戻らず、ログも流れる。
		let child = Command::new("xcrun")
			.args(["simctl", "launch", "--console-pty"])
			.args(["--terminate-running-process", &udid, BUNDLE_ID])
			.env(format!("SIMCTL_CHILD_{DEV_URL_ENV}"), url)
			.env(format!("SIMCTL_CHILD_{TOKEN_ENV}"), token)
			.stdin(Stdio::null())
			.spawn()
			.context("アプリを起動できません")?;
		Ok(Box::new(Simulated { child, udid }))
	}
}

/// `xcrun` を実行して標準出力を返す。
fn output(args: &[&str]) -> Result<String> {
	let out = Command::new("xcrun")
		.args(args)
		.output()
		.context("xcrun を実行できません。Xcode をインストールしてください")?;
	if !out.status.success() {
		let error = String::from_utf8_lossy(&out.stderr);
		bail!("xcrun {} が失敗しました: {}", args.join(" "), error.trim());
	}
	Ok(String::from_utf8(out.stdout)?)
}

/// 使うシミュレーターの UDID。名前の指定がなければ、起動中の iPhone、
/// それもなければ一番新しい iOS の iPhone を選ぶ。
fn pick_device(list: &Value, name: Option<&str>) -> Result<String> {
	let mut found = Vec::new();
	for (runtime, devices) in list["devices"]
		.as_object()
		.context("一覧の形式が違います")?
	{
		let Some((_, version)) = runtime.split_once("SimRuntime.iOS-") else {
			continue;
		};
		let version: Vec<u32> = version.split('-').filter_map(|n| n.parse().ok()).collect();
		for device in devices.as_array().into_iter().flatten() {
			let device_name = device["name"].as_str().unwrap_or_default();
			let wanted = match name {
				Some(name) => device_name == name,
				None => device_name.starts_with("iPhone"),
			};
			if let (true, Some(udid)) = (wanted, device["udid"].as_str()) {
				let booted = device["state"] == "Booted";
				found.push(((booted, version.clone()), udid.to_string()));
			}
		}
	}
	// 同じ条件なら一覧で先のものにする。
	found.reverse();
	found
		.into_iter()
		.max_by(|a, b| a.0.cmp(&b.0))
		.map(|(_, udid)| udid)
		.with_context(|| match name {
			Some(name) => format!("シミュレーター「{name}」がありません"),
			None => "iPhone のシミュレーターがありません。Xcode で追加してください".to_string(),
		})
}

/// シミュレーターで動いているアプリ。
struct Simulated {
	child: Child,
	udid: String,
}

impl App for Simulated {
	/// アプリが終了すると simctl も終了する。
	fn exited(&mut self) -> Result<Option<ExitStatus>> {
		Ok(self.child.try_wait()?)
	}
}

impl Drop for Simulated {
	/// simctl を止めるだけではアプリが残るので、アプリも終了させる。
	fn drop(&mut self) {
		let _ = self.child.kill();
		let _ = self.child.wait();
		let _ = output(&["simctl", "terminate", &self.udid, BUNDLE_ID]);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// 起動中を優先し、次に新しい iOS を選ぶ。
	#[test]
	fn picks_a_simulator() {
		let mut list = serde_json::json!({"devices": {
			"com.apple.CoreSimulator.SimRuntime.iOS-17-5": [
				{"name": "iPhone 15", "udid": "old", "state": "Shutdown"}],
			"com.apple.CoreSimulator.SimRuntime.iOS-18-2": [
				{"name": "iPad Air", "udid": "ipad", "state": "Booted"},
				{"name": "iPhone 16", "udid": "new", "state": "Shutdown"},
				{"name": "iPhone 16 Pro", "udid": "pro", "state": "Shutdown"}],
			"com.apple.CoreSimulator.SimRuntime.watchOS-11-0": [],
		}});
		assert_eq!(pick_device(&list, None).unwrap(), "new");
		assert_eq!(pick_device(&list, Some("iPad Air")).unwrap(), "ipad");
		assert!(pick_device(&list, Some("iPhone 99")).is_err());
		list["devices"]["com.apple.CoreSimulator.SimRuntime.iOS-17-5"][0]["state"] =
			"Booted".into();
		assert_eq!(pick_device(&list, None).unwrap(), "old");
	}
}
