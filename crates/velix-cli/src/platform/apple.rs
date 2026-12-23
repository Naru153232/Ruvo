//! macOS と iOS シミュレーター用のローカルアプリを作成して署名する。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};

/// 実行ファイルとメタデータをホスト別の場所に入れる。署名鍵の登録は不要。
pub(super) fn bundle(source: &Path, release_dir: &Path, package: &str) -> Result<PathBuf> {
	let app = release_dir.join("Velix.app");
	if app.try_exists()? {
		fs::remove_dir_all(&app)?;
	}
	let (contents, bin) = if package == "velix-shell-macos" {
		(app.join("Contents"), app.join("Contents/MacOS"))
	} else {
		(app.clone(), app.clone())
	};
	fs::create_dir_all(&bin)?;
	fs::copy(release_dir.join(package), bin.join(package))
		.context("ビルドした実行ファイルがありません")?;
	let plist = source.join("crates").join(package).join("Info.plist");
	fs::copy(&plist, contents.join("Info.plist"))
		.with_context(|| format!("{} がありません", plist.display()))?;
	sign(&app)?;
	Ok(app)
}

/// この Mac での動作確認用にアドホック署名し、バンドル全体を検証する。
pub(crate) fn sign(app: &Path) -> Result<()> {
	for args in [
		&["--force", "--sign", "-"][..],
		&["--verify", "--strict"][..],
	] {
		let result = Command::new("codesign")
			.args(args)
			.arg(app)
			.output()
			.context("codesign を実行できません")?;
		ensure!(
			result.status.success(),
			"codesign が失敗しました。{}",
			String::from_utf8_lossy(&result.stderr).trim()
		);
	}
	Ok(())
}

/// 許可画面に出す目的の説明を返す。使わないアプリには加えず、OS からも権限のない状態に見せる。
fn purposes(data: &crate::package::CompiledApp, macos: bool) -> Vec<(&'static str, &'static str)> {
	let mut purposes = Vec::new();

	if data.location && macos {
		purposes.push((
			"NSLocationUsageDescription",
			"操作したときに、おおよその位置を一度だけ確認します。",
		));
	}

	purposes
}

/// 開発用アプリとは別の識別子を割り当て、リソース追加後に署名し直す。
pub(super) fn package(
	artifact: &Path,
	staging: &Path,
	data: &crate::package::CompiledApp,
	macos: bool,
) -> Result<()> {
	fs::create_dir(staging)?;
	let app = staging.join("Velix.app");
	crate::cache::copy_artifact(artifact, &app)?;
	let (contents, resources) = if macos {
		(app.join("Contents"), app.join("Contents/Resources"))
	} else {
		(app.clone(), app.clone())
	};
	let plist = contents.join("Info.plist");
	let names = [
		("CFBundleIdentifier", data.identifier),
		("CFBundleShortVersionString", data.version),
		("CFBundleName", data.name),
		("CFBundleDisplayName", data.name),
	];

	for (key, value) in names.into_iter().chain(purposes(data, macos)) {
		let result = Command::new("plutil")
			.args(["-replace", key, "-string", value])
			.arg(&plist)
			.output()
			.context("plutil を実行できません")?;
		ensure!(
			result.status.success(),
			"Info.plist の {key} を設定できません"
		);
	}
	data.write(&resources)?;
	sign(&app)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::package::CompiledApp;

	/// 位置の利用だけを切り替えたアプリを作る。
	fn app(location: bool) -> CompiledApp<'static> {
		CompiledApp {
			name: "座標",
			version: "1.0.0",
			identifier: "app.sample",
			js: String::new(),
			notifications: false,
			location,
			resources: Vec::new(),
		}
	}

	/// 位置を使う macOS アプリだけに説明を入れる。iOS のホストはまだ位置に対応していない。
	#[test]
	fn location_purpose_requires_the_feature() {
		assert_eq!(
			purposes(&app(true), true)[0].0,
			"NSLocationUsageDescription"
		);
		assert!(purposes(&app(false), true).is_empty());
		assert!(purposes(&app(true), false).is_empty());
	}
}
