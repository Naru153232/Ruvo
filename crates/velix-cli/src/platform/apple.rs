//! macOS と iOS シミュレーター用のローカルアプリを作成して署名する。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};

/// Face ID の利用目的を書く項目。iOS の Info.plist には、開発用に最初から入れてある。
const FACE_ID_REASON: &str = "NSFaceIDUsageDescription";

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

/// アプリごとに変える Info.plist の値を並べる。
///
/// 利用目的の文は、許可の画面に OS が表示する。機能を使わないアプリには足さない。
fn settings(data: &crate::package::CompiledApp, macos: bool) -> Vec<(&'static str, String)> {
	let mut values = vec![
		("CFBundleIdentifier", data.identifier.to_owned()),
		("CFBundleShortVersionString", data.version.to_owned()),
		("CFBundleName", data.name.to_owned()),
		("CFBundleDisplayName", data.name.to_owned()),
	];

	if data.camera {
		values.push((
			"NSCameraUsageDescription",
			"ボタンを押したときに写真を一枚撮り、画面に表示します。".to_owned(),
		));
	}

	if data.location {
		let key = if macos {
			"NSLocationUsageDescription"
		} else {
			"NSLocationWhenInUseUsageDescription"
		};

		values.push((
			key,
			"操作したときに、おおよその位置を一度だけ確認します。".to_owned(),
		));
	}

	values
}

/// リンクのスキームを Info.plist に登録する。
///
/// Apple の OS はスキームだけでアプリを選ぶ。それより後ろの接頭辞は、アプリの Router が調べる。
fn register_links(plist: &Path, data: &crate::package::CompiledApp) -> Result<()> {
	if data.links.is_empty() {
		return Ok(());
	}

	let types = serde_json::json!([{
		"CFBundleTypeRole": "Viewer",
		"CFBundleURLName": data.identifier,
		"CFBundleURLSchemes": crate::links::schemes(data.links),
	}]);
	let result = Command::new("plutil")
		.args(["-replace", "CFBundleURLTypes", "-json", &types.to_string()])
		.arg(plist)
		.output()
		.context("plutil を実行できません")?;

	ensure!(
		result.status.success(),
		"Info.plist の CFBundleURLTypes を設定できません"
	);
	Ok(())
}

/// 開発用アプリとは別の識別子を割り当て、リソース追加後に署名し直す。
pub(super) fn package(
	source: &Path,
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

	for (key, value) in settings(data, macos) {
		let result = Command::new("plutil")
			.args(["-replace", key, "-string", &value])
			.arg(&plist)
			.output()
			.context("plutil を実行できません")?;

		ensure!(
			result.status.success(),
			"Info.plist の {key} を設定できません"
		);
	}

	// 開発用アプリのための説明を、本人確認を使わない配布版に残さない。
	if !macos && !data.biometrics {
		let removed = Command::new("plutil")
			.args(["-remove", FACE_ID_REASON])
			.arg(&plist)
			.output()
			.context("plutil を実行できません")?;

		ensure!(
			removed.status.success(),
			"Info.plist の {FACE_ID_REASON} を除けません"
		);
	}

	register_links(&plist, data)?;
	data.write(&resources)?;
	super::apple_assets::add(&data.branding, &app, &resources, &plist, macos)?;
	super::apple_native::add(source, data, &app, &plist, macos)?;
	super::apple_widgets::add(source, data, &app, &plist, macos)?;
	sign(&app)
}

#[cfg(test)]
mod tests {
	use super::*;

	/// カメラか位置を使う iOS と macOS の配布版だけに、利用目的の文を足す。
	#[test]
	fn explains_only_the_used_permissions() {
		let keys = |camera, location, macos| {
			let app = crate::package::CompiledApp {
				name: "旅の一枚",
				version: "1.0.0",
				identifier: "com.example.app",
				links: &[],
				js: String::new(),
				notifications: false,
				location,
				camera,
				network: false,
				clipboard: false,
				biometrics: false,
				audio: false,
				video: false,
				native: Default::default(),
				code: None,
				info_plist: &Default::default(),
				widgets: &[],
				resources: Vec::new(),
				branding: Default::default(),
			};
			let values = settings(&app, macos);

			assert!(values.iter().all(|(_, value)| !value.is_empty()));
			values.into_iter().map(|(key, _)| key).collect::<Vec<_>>()
		};
		let base = keys(false, false, false);

		assert!(!base.iter().any(|key| key.ends_with("UsageDescription")));

		for macos in [true, false] {
			assert_eq!(
				keys(true, false, macos).last(),
				Some(&"NSCameraUsageDescription")
			);
		}

		assert_eq!(
			keys(false, true, true).last(),
			Some(&"NSLocationUsageDescription")
		);
		assert_eq!(
			keys(false, true, false).last(),
			Some(&"NSLocationWhenInUseUsageDescription")
		);
	}
}
