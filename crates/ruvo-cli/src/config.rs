//! プロジェクト設定の既定値、型検査とホスト別の制約をまとめる。

use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::path::Path;

use anyhow::{Context, Result, ensure};
use ruvo_compiler::{CONFIG_FILE, MAX_CONFIG_BYTES, parse_config};
use serde::Deserialize;

use crate::cache::Optimization;
use crate::platform::{Platform, host_platform};

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Config {
	pub name: String,
	pub version: String,
	pub app_id: Option<String>,
	/// プロジェクトからの相対パスで指定する、正方形の PNG。
	pub icon: Option<String>,
	pub splash: Option<SplashScreen>,
	pub platforms: Option<Vec<Platform>>,
	pub permissions: Permissions,
	/// ストアに送る版の通し番号。提出のたびに増やす。省略時は 1。
	pub build_number: Option<u32>,
	/// `--release` の署名に使う鍵の場所と名前。合言葉は書かず、環境変数で渡す。
	pub signing: Signing,
	/// 同梱版を開けるリンクの接頭辞。OS に登録する。
	pub links: Vec<String>,
	pub widgets: Vec<Widget>,
	/// iOS と macOS の Info.plist に足す項目。Swift のコードが使う機能の利用目的などを書く。
	pub info_plist: serde_json::Map<String, serde_json::Value>,
	/// アプリのネイティブコードだけが使う外部ライブラリ。
	pub dependencies: Dependencies,
	pub development: Development,
	pub build: Build,
}

/// 書いたアプリだけが取得する外部ライブラリ。
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Dependencies {
	/// Maven の座標。`グループ:名前:版`。
	pub android: Vec<String>,
	/// NuGet のパッケージ名と版。
	pub windows: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Development {
	pub hot_reload: bool,
	pub preserve_state: bool,
	pub open_browser: bool,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Build {
	pub optimize: Optimization,
	pub tree_shaking: bool,
	pub minify: bool,
}

/// ホーム画面などに置くウィジェット。中身はアプリが実行中に送る。
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Widget {
	/// アプリのコードで指定する名前。
	pub name: String,
	/// OS の追加画面で利用者に見せる名前。
	pub title: String,
	#[serde(default)]
	pub size: WidgetSize,
}

/// 置いたときの最初の大きさ。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WidgetSize {
	#[default]
	Small,
	Medium,
	Large,
}

/// 起動画面の指定。
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct SplashScreen {
	pub image: Option<String>,
	pub background_color: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Permissions {
	/// 省略しても、位置の SDK を import すれば権限を書く。
	location: Option<LocationScope>,
	/// 許可の画面に出す説明を置き換える。
	pub messages: Messages,
}

/// 配布用の署名の指定。同じ内容の環境変数があれば、そちらを優先する。
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Signing {
	pub android: AndroidSigning,
	pub ios: IosSigning,
	pub macos: MacosSigning,
	pub windows: WindowsSigning,
}

/// macOS の配布用の証明書。
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MacosSigning {
	/// キーチェーンにある証明書の名前。
	pub identity: Option<String>,
}

/// Windows の署名に使う証明書。合言葉が要らないように、証明書ストアから選ぶ。
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WindowsSigning {
	/// 証明書の拇印 (SHA-1 の 16 進 40 桁)。
	pub thumbprint: Option<String>,
}

/// Android のアップロード鍵。
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct AndroidSigning {
	pub keystore: Option<String>,
	pub key_alias: Option<String>,
}

/// iOS の配布用の証明書と、プロビジョニングプロファイル。
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct IosSigning {
	/// キーチェーンにある証明書の名前。
	pub identity: Option<String>,
	pub provisioning_profile: Option<String>,
	/// ウィジェットとライブアクティビティの拡張機能 (`<appId>.widgets`) 向け。
	pub widget_provisioning_profile: Option<String>,
}

/// Apple の利用目的の説明。省略した項目は既定の文を使う。
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Messages {
	pub camera: Option<String>,
	pub location: Option<String>,
	pub face_id: Option<String>,
	pub contacts: Option<String>,
	pub calendar: Option<String>,
	pub reminders: Option<String>,
	pub photos: Option<String>,
	pub photos_add: Option<String>,
	pub motion: Option<String>,
}

impl Messages {
	/// 指定された文をすべて返す。
	fn specified(&self) -> impl Iterator<Item = &String> {
		[
			&self.camera,
			&self.location,
			&self.face_id,
			&self.contacts,
			&self.calendar,
			&self.reminders,
			&self.photos,
			&self.photos_add,
			&self.motion,
		]
		.into_iter()
		.flatten()
	}
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum LocationScope {
	Approximate,
}

impl Default for Development {
	/// 保存した変更をすぐに確認できる設定。
	fn default() -> Self {
		Self {
			hot_reload: true,
			preserve_state: true,
			open_browser: true,
		}
	}
}

impl Default for Build {
	/// 既定で未使用のモジュールと JS の余分な空白を取り除く。
	fn default() -> Self {
		Self {
			optimize: Optimization::Balanced,
			tree_shaking: true,
			minify: true,
		}
	}
}

impl Default for Config {
	/// 設定なしでも従来のローカル用識別子と表示名で起動する。
	fn default() -> Self {
		Self {
			name: "Ruvo".to_owned(),
			version: "0.1.0".to_owned(),
			app_id: None,
			icon: None,
			splash: None,
			platforms: None,
			permissions: Permissions::default(),
			build_number: None,
			signing: Signing::default(),
			links: Vec::new(),
			widgets: Vec::new(),
			info_plist: serde_json::Map::new(),
			dependencies: Dependencies::default(),
			development: Development::default(),
			build: Build::default(),
		}
	}
}

impl Config {
	/// 設定がなければ既定値を使う。読み込み失敗は明示し、外部のリンクをたどらない。
	pub fn load(root: &Path) -> Result<Self> {
		let path = root.join(CONFIG_FILE);
		let metadata = match fs::symlink_metadata(&path) {
			Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Self::default()),
			other => other.with_context(|| format!("Cannot check {}", path.display()))?,
		};

		ensure!(metadata.is_file(), "{CONFIG_FILE} must be a regular file");
		let mut source = String::new();

		File::open(&path)?
			.take(MAX_CONFIG_BYTES as u64 + 1)
			.read_to_string(&mut source)
			.with_context(|| format!("Cannot read {} as UTF-8", path.display()))?;
		Self::parse(&source).with_context(|| format!("Check the settings in {}", path.display()))
	}

	/// CLI と OS の両方が受け取れる名前、版、対象だけを許可する。
	fn parse(source: &str) -> Result<Self> {
		let config: Self = serde_json::from_value(parse_config(source)?)?;

		ensure!(
			valid_title(&config.name),
			"name must be 1 to 60 characters, without surrounding spaces or control characters"
		);
		let version = &config.version;

		ensure!(
			version.split('.').count() == 3
				&& version.split('.').all(|part| !part.is_empty()
					&& part.len() <= 9
					&& (part == "0" || !part.starts_with('0'))
					&& part.bytes().all(|c| c.is_ascii_digit())),
			"version must be three integers such as 1.0.0"
		);

		if let Some(id) = &config.app_id {
			ensure!(
				valid_id(id),
				"appId must be dot-separated alphanumerics starting with a letter, such as com.example.myapp, and not the development ID"
			);
		}

		if config.permissions.location.is_some() {
			ensure!(
				config
					.app_id
					.as_ref()
					.is_some_and(|id| !id.eq_ignore_ascii_case("dev.ruvo.app.local")),
				"permissions.location requires an appId specific to the app"
			);
		}

		ensure!(
			config
				.build_number
				.is_none_or(|number| (1..=2_100_000_000).contains(&number)),
			"buildNumber must be an integer from 1 to 2100000000"
		);
		ensure!(
			config.permissions.messages.specified().all(|text| {
				text.trim() == text
					&& !text.is_empty()
					&& text.chars().count() <= 200
					&& !text.chars().any(char::is_control)
			}),
			"permissions.messages text must be 1 to 200 characters, without surrounding spaces or control characters"
		);

		if !config.links.is_empty() {
			crate::links::check(&config.links)?;
			// 既定の識別子は複数の試作で共有するため、リンクの宛先が入れ替わってしまう。
			ensure!(
				config
					.app_id
					.as_ref()
					.is_some_and(|id| !id.eq_ignore_ascii_case("dev.ruvo.app.local")),
				"links requires an appId specific to the app"
			);
		}

		check_dependencies(&config.dependencies)?;
		check_widgets(&config.widgets)?;
		check_info_plist(&config.info_plist)?;

		if let Some(list) = &config.platforms {
			ensure!(
				!list.is_empty() && list.iter().enumerate().all(|(i, p)| !list[..i].contains(p)),
				"platforms must list at least one target without duplicates"
			);
		}

		Ok(config)
	}

	/// 権限は import した SDK から決まる。ウィジェットだけは設定も必要。
	pub fn features(
		&self,
		mut used: ruvo_compiler::NativeFeatures,
	) -> ruvo_compiler::NativeFeatures {
		used.widgets &= !self.widgets.is_empty();
		used
	}

	/// ユーザー指定の識別子は全環境で同一とする。省略時は開発用と区別する。
	pub fn identifier(&self, platform: Platform) -> &str {
		self.app_id
			.as_deref()
			.unwrap_or(if platform == Platform::Macos {
				"dev.ruvo.app.local.macos"
			} else {
				"dev.ruvo.app.local"
			})
	}

	/// 設定で除外された対象のビルドや起動は準備の前に止める。
	pub fn check_platform(&self, platform: Platform) -> Result<()> {
		ensure!(
			self.platforms
				.as_ref()
				.is_none_or(|list| list.contains(&platform)),
			"platforms in {CONFIG_FILE} does not include {}",
			platform.name()
		);
		Ok(())
	}

	/// 引数がなければホストを優先し、対象外なら設定の先頭を使用する。
	pub fn targets(&self, mut requested: Vec<Platform>) -> Result<Vec<Platform>> {
		if requested.is_empty() {
			let host = host_platform();
			let target = self
				.platforms
				.as_deref()
				.filter(|items| !items.contains(&host))
				.and_then(|items| items.first())
				.copied()
				.unwrap_or(host);

			requested.push(target);
		}

		let mut targets = Vec::new();

		for platform in requested {
			self.check_platform(platform)?;

			if !targets.contains(&platform) {
				targets.push(platform);
			}
		}

		Ok(targets)
	}
}

/// 利用者に見せる名前に、前後の空白、制御文字と XML に書けない文字を認めない。
fn valid_title(title: &str) -> bool {
	!title.is_empty()
		&& title.trim() == title
		&& title.chars().count() <= 60
		&& !title
			.chars()
			.any(|c| c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}'))
}

/// ウィジェットの数と名前を確かめる。名前の規則は Engine の widgets.rs と合わせる。
fn check_widgets(widgets: &[Widget]) -> Result<()> {
	let max = ruvo_android_package::MAX_WIDGETS;

	ensure!(widgets.len() <= max, "At most {max} widgets are allowed");

	for (index, widget) in widgets.iter().enumerate() {
		let name = &widget.name;

		ensure!(
			name.len() <= 40
				&& name.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
				&& name
					.bytes()
					.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-'),
			"widgets name must be up to 40 lowercase letters, digits or hyphens, starting with a lowercase letter"
		);
		ensure!(
			!widgets[..index].iter().any(|other| other.name == *name),
			"Duplicate widgets name: {name}"
		);
		ensure!(
			valid_title(&widget.title),
			"widgets title must be 1 to 60 characters, without surrounding spaces or control characters"
		);
	}

	Ok(())
}

/// 名前と版はビルドの設定と引数になるので、使える文字を限る。
fn check_dependencies(list: &Dependencies) -> Result<()> {
	let plain = |text: &str| {
		!text.is_empty()
			&& !text.starts_with('-')
			&& text
				.chars()
				.all(|letter| letter.is_ascii_alphanumeric() || "._-+".contains(letter))
	};

	ensure!(
		list.android
			.iter()
			.all(|name| name.split(':').count() == 3 && name.split(':').all(plain)),
		"dependencies.android entries must look like com.example:library:1.0.0"
	);
	ensure!(
		list.windows
			.iter()
			.all(|(name, version)| plain(name) && plain(version)),
		"dependencies.windows entries need a package name and a version"
	);
	Ok(())
}

/// Ruvo が決める項目と、書き方の分からない値は受け付けない。
fn check_info_plist(values: &serde_json::Map<String, serde_json::Value>) -> Result<()> {
	use serde_json::Value;

	for (key, value) in values {
		ensure!(
			!key.is_empty()
				&& key.bytes().all(|c| c.is_ascii_alphanumeric())
				&& !key.starts_with("CFBundle"),
			"{key} cannot be set in infoPlist. Use entries such as NSCameraUsageDescription"
		);
		let text = |value: &Value| value.as_str().is_some_and(|text| !text.trim().is_empty());
		let valid = match value {
			Value::Bool(_) => true,
			Value::Array(items) => !items.is_empty() && items.iter().all(text),
			other => text(other),
		};

		ensure!(
			valid,
			"infoPlist {key} must be a string, a boolean or an array of strings"
		);
	}

	Ok(())
}

/// アプリ識別子は Apple と Android に共通の英数字と区切りに限定する。
fn valid_id(id: &str) -> bool {
	id.len() <= 200
		&& id.contains('.')
		&& !matches!(
			id.to_ascii_lowercase().as_str(),
			"dev.ruvo.shell" | "dev.ruvo.shell.macos"
		)
		&& id.split('.').all(|part| {
			part.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
				&& part.bytes().all(|c| c.is_ascii_alphanumeric())
		})
}

#[cfg(test)]
mod tests {
	use super::*;

	/// 既定値を部分上書きし、複数の指定があっても同じホストを二度起動しない。
	#[test]
	fn partial_config_and_targets() {
		let dir = tempfile::tempdir().unwrap();

		assert!(Config::load(dir.path()).unwrap().development.preserve_state);
		fs::write(
			dir.path().join(CONFIG_FILE),
			"export default {
			name: '試作', platforms: ['web'], development: { openBrowser: false },
			build: { optimize: 'size', minify: false }
		}",
		)
		.unwrap();
		let config = Config::load(dir.path()).unwrap();

		assert_eq!(config.name, "試作");
		assert!(config.development.hot_reload && !config.development.open_browser);
		assert!(!config.build.minify && config.build.tree_shaking);
		assert!(matches!(config.build.optimize, Optimization::Size));
		assert_eq!(config.targets(vec![]).unwrap(), [Platform::Web]);
		assert_eq!(
			config.targets(vec![Platform::Web; 2]).unwrap(),
			[Platform::Web]
		);
		assert!(config.check_platform(Platform::Android).is_err());
	}

	/// 位置の API を使えば、設定がなくても権限を有効にする。
	#[test]
	fn location_permission_follows_import() {
		let wants = ruvo_compiler::NativeFeatures {
			location: true,
			..Default::default()
		};

		assert!(Config::default().features(wants).location);
		assert!(!Config::default().features(Default::default()).location);
	}

	/// 不正な識別子、設定ミスや秘密情報を含み得る追加項目は通さない。
	#[test]
	fn invalid_values() {
		for item in [
			"permissions: { location: 'approximate' }",
			"appId: 'dev.ruvo.app.local', permissions: { location: 'approximate' }",
			"appId: 'app.sample', permissions: { location: 'precise' }",
			"appId: 'app.sample', permissions: { background: true }",
			"appId: 'application'",
			"appId: 'a..b'",
			"appId: 'dev.ruvo.shell'",
			"appId: 'com.bad-application'",
			"appId: 'a.2name'",
			"version: '1.02.3'",
			"version: '1.0'",
			"name: '  '",
			"name: 'a\\nb'",
			"platforms: []",
			"platforms: ['ios', 'ios']",
			"development: { open: true }",
			"build: { signingKey: 'x' }",
			"build: { optimize: 'all' }",
			"permissions: { messages: { camera: '' } }",
			"permissions: { messages: { microphone: 'a' } }",
		] {
			assert!(
				Config::parse(&format!("export default {{ {item} }}")).is_err(),
				"{item}"
			);
		}
	}
}
