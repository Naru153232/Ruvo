//! macOS と iOS の配布版に、アプリのアイコンと起動画面を入れる。
//!
//! 画像の変換は OS 付属の `sips`、iOS の起動画面の素材は Xcode の `actool` を使う。

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use crate::branding::{Branding, Splash};

/// iOS のアイコンのファイル名と一辺の画素数。
const IOS_ICONS: [(&str, u32); 4] = [
	("AppIcon60x60@2x.png", 120),
	("AppIcon60x60@3x.png", 180),
	("AppIcon76x76@2x~ipad.png", 152),
	("AppIcon83.5x83.5@2x~ipad.png", 167),
];

/// 署名の前に素材を置き、Info.plist から参照させる。指定がなければ何も変えない。
pub(super) fn add(
	branding: &Branding,
	app: &Path,
	resources: &Path,
	plist: &Path,
	macos: bool,
) -> Result<()> {
	if let Some(icon) = &branding.icon {
		if macos {
			mac_icon(icon, resources, plist)?;
		} else {
			ios_icon(icon, app, plist)?;
		}
	}

	// macOS のアプリには起動画面がない。
	if let Some(splash) = &branding.splash
		&& !macos
	{
		ios_splash(splash, app, plist)?;
	}

	Ok(())
}

/// 指定の大きさにした正方形の PNG を作る。
fn resize(from: &Path, to: &Path, size: u32) -> Result<()> {
	let size = size.to_string();

	run(Command::new("sips")
		.args(["-z", &size, &size])
		.arg(from)
		.arg("--out")
		.arg(to))
}

/// Dock と Finder に表示する icns を作る。
fn mac_icon(icon: &Path, resources: &Path, plist: &Path) -> Result<()> {
	let work = tempfile::tempdir()?;
	let large = work.path().join("icon.png");

	// icns に変換できる大きさは決まっているので、先にそろえる。
	resize(icon, &large, 1024)?;
	run(Command::new("sips")
		.args(["-s", "format", "icns"])
		.arg(&large)
		.arg("--out")
		.arg(resources.join("AppIcon.icns")))?;
	// `plutil -json` は文字列だけの値を受け付けないので、ここは -string を使う。
	run(Command::new("plutil")
		.args(["-replace", "CFBundleIconFile", "-string", "AppIcon"])
		.arg(plist))
}

/// iPhone と iPad のホーム画面に使う大きさをそろえる。
fn ios_icon(icon: &Path, app: &Path, plist: &Path) -> Result<()> {
	for (name, size) in IOS_ICONS {
		resize(icon, &app.join(name), size)?;
	}

	let phone = json!({"CFBundlePrimaryIcon": {"CFBundleIconFiles": ["AppIcon60x60"]}});
	let pad = json!({
		"CFBundlePrimaryIcon": {"CFBundleIconFiles": ["AppIcon60x60", "AppIcon76x76", "AppIcon83.5x83.5"]}
	});

	set(plist, "CFBundleIcons", &phone)?;
	set(plist, "CFBundleIcons~ipad", &pad)
}

/// 背景色と画像を素材カタログにまとめ、起動画面に指定する。
fn ios_splash(splash: &Splash, app: &Path, plist: &Path) -> Result<()> {
	let work = tempfile::tempdir()?;
	let catalog = work.path().join("Assets.xcassets");
	let info = json!({"author": "xcode", "version": 1});
	let part = |start: usize| format!("0x{}", &splash.color[start..start + 2]);

	write_contents(&catalog, &json!({ "info": info }))?;
	write_contents(
		&catalog.join("VelixSplash.colorset"),
		&json!({
			"colors": [{"idiom": "universal", "color": {
				"color-space": "srgb",
				"components": {"red": part(1), "green": part(3), "blue": part(5), "alpha": "1.000"},
			}}],
			"info": info,
		}),
	)?;

	let mut screen = json!({"UIColorName": "VelixSplash"});

	if let Some(image) = &splash.image {
		let set = catalog.join("VelixSplashImage.imageset");

		write_contents(
			&set,
			&json!({
				"images": [{"idiom": "universal", "filename": "image.png", "scale": "3x"}],
				"info": info,
			}),
		)?;
		fs::copy(image, set.join("image.png"))?;
		screen["UIImageName"] = json!("VelixSplashImage");
	}

	run(Command::new("xcrun")
		.arg("actool")
		.arg(&catalog)
		.arg("--compile")
		.arg(app)
		.args(["--platform", "iphonesimulator"])
		.args(["--target-device", "iphone", "--target-device", "ipad"])
		.args(["--minimum-deployment-target", "15.0"]))?;
	ensure!(
		app.join("Assets.car").is_file(),
		"起動画面の素材を作成できません"
	);
	set(plist, "UILaunchScreen", &screen)
}

/// 素材カタログの 1 つのフォルダと、その説明を書く。
fn write_contents(folder: &Path, value: &Value) -> Result<()> {
	fs::create_dir_all(folder)?;
	fs::write(folder.join("Contents.json"), value.to_string())?;
	Ok(())
}

/// Info.plist の 1 項目を置き換える。
fn set(plist: &Path, key: &str, value: &Value) -> Result<()> {
	run(Command::new("plutil")
		.args(["-replace", key, "-json", &value.to_string()])
		.arg(plist))
}

/// 道具を実行し、失敗したら出力を示す。
fn run(command: &mut Command) -> Result<()> {
	let name = command.get_program().to_string_lossy().into_owned();
	let result = command
		.output()
		.with_context(|| format!("{name} を実行できません"))?;

	ensure!(
		result.status.success(),
		"{name} が失敗しました。{}{}",
		String::from_utf8_lossy(&result.stdout).trim(),
		String::from_utf8_lossy(&result.stderr).trim()
	);
	Ok(())
}
