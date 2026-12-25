//! `ruvo build --release` の署名の指定を、環境変数と設定から集めて確かめる。
//!
//! 合言葉は環境変数の名前だけを持ち回り、値は読み取らず、引数にも出力にも出さない。

use std::env;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};

use crate::cache::Optimization;
use crate::config::Config;
use crate::platform::Platform;

const STORE_PASSWORD: &str = "RUVO_ANDROID_KEYSTORE_PASSWORD";
const KEY_PASSWORD: &str = "RUVO_ANDROID_KEY_PASSWORD";

/// ストア向けのビルドの指定。
#[derive(Debug, Clone)]
pub enum Release {
	Android(AndroidRelease),
	Ios(IosRelease),
}

/// AAB の署名に使うもの。
#[derive(Debug, Clone)]
pub struct AndroidRelease {
	pub keystore: PathBuf,
	pub alias: String,
	/// 合言葉を持つ環境変数の名前。
	pub store_password_env: &'static str,
	pub key_password_env: &'static str,
	/// bundletool の jar。なければ `bundletool` コマンドを使う。
	pub bundletool: Option<PathBuf>,
	pub build_number: u32,
}

/// IPA の署名に使うもの。
#[derive(Debug, Clone)]
pub struct IosRelease {
	pub identity: String,
	pub profile: PathBuf,
	/// 拡張機能を持つアプリだけが必要とする。
	pub widget_profile: Option<PathBuf>,
	pub build_number: u32,
}

/// 環境変数を優先し、なければ設定の値を使う。空の値は指定がないとみなす。
fn value(variable: &str, configured: &Option<String>) -> Option<String> {
	env::var(variable)
		.ok()
		.or_else(|| configured.clone())
		.filter(|text| !text.is_empty())
}

/// 必要な指定を取り出す。
fn required(variable: &str, key: &str, configured: &Option<String>) -> Result<String> {
	value(variable, configured).with_context(|| {
		format!(
			"Signing is not configured. Set the environment variable {variable} or {key} in ruvo.config.ts"
		)
	})
}

/// 相対パスはプロジェクトから数える。ファイルの中身は読まない。
fn file(root: &Path, path: &str) -> Result<PathBuf> {
	let path = root.join(path);

	ensure!(path.is_file(), "{} does not exist", path.display());
	path.canonicalize()
		.with_context(|| format!("Cannot open {}", path.display()))
}

impl Release {
	/// 時間のかかる処理の前に、足りない指定をまとめて知らせる。
	pub fn resolve(root: &Path, platform: Platform, config: &Config) -> Result<Self> {
		ensure!(
			config
				.app_id
				.as_ref()
				.is_some_and(|id| !id.eq_ignore_ascii_case("dev.ruvo.app.local")),
			"--release requires an appId specific to the app"
		);
		ensure!(
			!matches!(config.build.optimize, Optimization::Debug),
			"--release does not allow optimize debug"
		);
		let build_number = config.build_number.unwrap_or(1);

		match platform {
			Platform::Android => {
				let signing = &config.signing.android;
				let keystore = required(
					"RUVO_ANDROID_KEYSTORE",
					"signing.android.keystore",
					&signing.keystore,
				)?;
				let alias = required(
					"RUVO_ANDROID_KEY_ALIAS",
					"signing.android.keyAlias",
					&signing.key_alias,
				)?;

				ensure!(
					env::var_os(STORE_PASSWORD).is_some(),
					"Set the keystore password in the environment variable {STORE_PASSWORD}"
				);
				// 鍵の合言葉を分けていなければ、キーストアと同じものを使う。
				let key_password_env = if env::var_os(KEY_PASSWORD).is_some() {
					KEY_PASSWORD
				} else {
					STORE_PASSWORD
				};

				Ok(Self::Android(AndroidRelease {
					keystore: file(root, &keystore)?,
					alias,
					store_password_env: STORE_PASSWORD,
					key_password_env,
					bundletool: env::var_os("RUVO_BUNDLETOOL").map(PathBuf::from),
					build_number,
				}))
			}
			Platform::Ios => {
				let signing = &config.signing.ios;
				let identity = required(
					"RUVO_IOS_IDENTITY",
					"signing.ios.identity",
					&signing.identity,
				)?;
				let profile = required(
					"RUVO_IOS_PROVISIONING_PROFILE",
					"signing.ios.provisioningProfile",
					&signing.provisioning_profile,
				)?;

				// App Store は、アイコンのないアプリを受け付けない。
				ensure!(
					config.icon.is_some(),
					"iOS --release requires icon (1024 pixel PNG without transparency)"
				);
				let widget_profile = value(
					"RUVO_IOS_WIDGET_PROVISIONING_PROFILE",
					&signing.widget_provisioning_profile,
				)
				.map(|path| file(root, &path))
				.transpose()?;

				Ok(Self::Ios(IosRelease {
					widget_profile,
					identity,
					profile: file(root, &profile)?,
					build_number,
				}))
			}
			_ => bail!("--release supports only ios and android"),
		}
	}
}
