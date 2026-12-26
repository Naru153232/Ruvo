//! Android の配布版に入れるアイコンと起動画面のリソースを書き出す。

use std::fs;
use std::path::Path;

use anyhow::Result;

use crate::branding::{Branding, Splash};

/// 起動画面を指定したときに使うテーマの親。マニフェストの標準の指定と同じ。
const PARENT: &str = "@android:style/Theme.Material.Light.NoActionBar";

/// 指定があるものだけをリソースにして、マニフェストから参照させる。
pub(super) fn apply(branding: &Branding, res: &Path, manifest: &mut String) -> Result<()> {
	if let Some(icon) = &branding.icon {
		copy(icon, &res.join("drawable-nodpi"), "ruvo_icon.png")?;
		*manifest = manifest.replace(
			"android:allowBackup=\"false\"",
			"android:icon=\"@drawable/ruvo_icon\"\n\t\tandroid:allowBackup=\"false\"",
		);
	}

	if let Some(splash) = &branding.splash {
		write_splash(splash, res)?;
		*manifest = manifest.replace(
			&format!("android:theme=\"{PARENT}\""),
			"android:theme=\"@style/RuvoTheme\"",
		);
	}

	Ok(())
}

/// Android 12 より前は窓の背景、12 以降は OS の起動画面の属性で表示する。
fn write_splash(splash: &Splash, res: &Path) -> Result<()> {
	let mut layers = "<item android:drawable=\"@color/ruvo_splash\"/>".to_owned();
	let background = "<item name=\"android:windowBackground\">@drawable/ruvo_splash</item>";
	let mut modern = format!(
		"{background}<item name=\"android:windowSplashScreenBackground\">@color/ruvo_splash</item>"
	);

	if let Some(image) = &splash.image {
		copy(image, &res.join("drawable-xxhdpi"), "ruvo_splash_image.png")?;
		// アイコンを流用するときは、画面からはみ出ないように大きさを指定する。
		let size = if splash.from_icon {
			" android:width=\"120dp\" android:height=\"120dp\" android:gravity=\"center\""
		} else {
			""
		};

		layers.push_str(&format!(
			"<item{size}><bitmap android:src=\"@drawable/ruvo_splash_image\" android:gravity=\"center\"/></item>"
		));
		modern.push_str(
			"<item name=\"android:windowSplashScreenAnimatedIcon\">@drawable/ruvo_splash_image</item>",
		);
	}

	write(
		&res.join("drawable"),
		"ruvo_splash.xml",
		&format!(
			"<layer-list xmlns:android=\"http://schemas.android.com/apk/res/android\">{layers}</layer-list>"
		),
	)?;
	write(
		&res.join("values"),
		"ruvo.xml",
		&format!(
			"<resources><color name=\"ruvo_splash\">{}</color><style name=\"RuvoTheme\" parent=\"{PARENT}\">{background}</style></resources>",
			splash.color
		),
	)?;
	write(
		&res.join("values-v31"),
		"ruvo.xml",
		&format!(
			"<resources><style name=\"RuvoTheme\" parent=\"{PARENT}\">{modern}</style></resources>"
		),
	)
}

/// リソースのフォルダを作って画像を置く。
fn copy(from: &Path, folder: &Path, name: &str) -> Result<()> {
	fs::create_dir_all(folder)?;
	fs::copy(from, folder.join(name))?;
	Ok(())
}

/// リソースのフォルダを作って XML を書く。
fn write(folder: &Path, name: &str, body: &str) -> Result<()> {
	fs::create_dir_all(folder)?;
	fs::write(folder.join(name), body)?;
	Ok(())
}
