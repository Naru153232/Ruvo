//! プロジェクト設定の既定値、型検査とホスト別の制約をまとめる。

use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use velix_compiler::{CONFIG_FILE, MAX_CONFIG_BYTES, parse_config};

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
	/// 同梱版を開けるリンクの接頭辞。OS に登録する。
	pub links: Vec<String>,
	pub widgets: Vec<Widget>,
	/// iOS と macOS の Info.plist に足す項目。Swift のコードが使う機能の利用目的などを書く。
	pub info_plist: serde_json::Map<String, serde_json::Value>,
	pub development: Development,
	pub build: Build,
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
	location: Option<LocationScope>,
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
			name: "Velix".to_owned(),
			version: "0.1.0".to_owned(),
			app_id: None,
			icon: None,
			splash: None,
			platforms: None,
			permissions: Permissions::default(),
			links: Vec::new(),
			widgets: Vec::new(),
			info_plist: serde_json::Map::new(),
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
			other => other.with_context(|| format!("{} を確認できません", path.display()))?,
		};

		ensure!(
			metadata.is_file(),
			"{CONFIG_FILE} は通常のファイルにしてください"
		);
		let mut source = String::new();

		File::open(&path)?
			.take(MAX_CONFIG_BYTES as u64 + 1)
			.read_to_string(&mut source)
			.with_context(|| format!("{} を UTF-8 で読めません", path.display()))?;
		Self::parse(&source).with_context(|| format!("{} の設定を確認してください", path.display()))
	}

	/// CLI と OS の両方が受け取れる名前、版、対象だけを許可する。
	fn parse(source: &str) -> Result<Self> {
		let config: Self = serde_json::from_value(parse_config(source)?)?;

		ensure!(
			valid_title(&config.name),
			"name は前後の空白と制御文字を除き、1 〜 60 文字で指定してください"
		);
		let version = &config.version;

		ensure!(
			version.split('.').count() == 3
				&& version.split('.').all(|part| !part.is_empty()
					&& part.len() <= 9
					&& (part == "0" || !part.starts_with('0'))
					&& part.bytes().all(|c| c.is_ascii_digit())),
			"version は 1.0.0 のように 3 個の整数で指定してください"
		);

		if let Some(id) = &config.app_id {
			ensure!(
				valid_id(id),
				"appId は com.example.myapp のように英字で始まる英数字を . で区切り、開発用の ID を避けてください"
			);
		}

		if config.permissions.location.is_some() {
			ensure!(
				config
					.app_id
					.as_ref()
					.is_some_and(|id| !id.eq_ignore_ascii_case("dev.velix.app.local")),
				"permissions.location を使うときはアプリ専用の appId を指定してください"
			);
		}

		if !config.links.is_empty() {
			crate::links::check(&config.links)?;
			// 既定の識別子は複数の試作で共有するため、リンクの宛先が入れ替わってしまう。
			ensure!(
				config
					.app_id
					.as_ref()
					.is_some_and(|id| !id.eq_ignore_ascii_case("dev.velix.app.local")),
				"links を使うときはアプリ専用の appId を指定してください"
			);
		}

		check_widgets(&config.widgets)?;
		check_info_plist(&config.info_plist)?;

		if let Some(list) = &config.platforms {
			ensure!(
				!list.is_empty() && list.iter().enumerate().all(|(i, p)| !list[..i].contains(p)),
				"platforms に対象を重複なく 1 件以上指定してください"
			);
		}

		Ok(config)
	}

	/// 位置の権限は明示したアプリのみに限定する。名前空間 import だけでは有効にしない。
	pub fn features(
		&self,
		mut used: velix_compiler::NativeFeatures,
	) -> velix_compiler::NativeFeatures {
		used.location &= self.permissions.location.is_some();
		used.widgets &= !self.widgets.is_empty();
		used
	}

	/// ユーザー指定の識別子は全環境で同一とする。省略時は開発用と区別する。
	pub fn identifier(&self, platform: Platform) -> &str {
		self.app_id
			.as_deref()
			.unwrap_or(if platform == Platform::Macos {
				"dev.velix.app.local.macos"
			} else {
				"dev.velix.app.local"
			})
	}

	/// 設定で除外された対象のビルドや起動は準備の前に止める。
	pub fn check_platform(&self, platform: Platform) -> Result<()> {
		ensure!(
			self.platforms
				.as_ref()
				.is_none_or(|list| list.contains(&platform)),
			"{CONFIG_FILE} の platforms に {} が含まれていません",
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
	let max = velix_android_package::MAX_WIDGETS;

	ensure!(
		widgets.len() <= max,
		"widgets に指定できるのは {max} 個までです"
	);

	for (index, widget) in widgets.iter().enumerate() {
		let name = &widget.name;

		ensure!(
			name.len() <= 40
				&& name.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
				&& name
					.bytes()
					.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-'),
			"widgets の name は英小文字で始まる 40 文字以内の英小文字、数字、ハイフンで指定してください"
		);
		ensure!(
			!widgets[..index].iter().any(|other| other.name == *name),
			"widgets の name が重複しています: {name}"
		);
		ensure!(
			valid_title(&widget.title),
			"widgets の title は前後の空白と制御文字を除き、1 〜 60 文字で指定してください"
		);
	}

	Ok(())
}

/// Velix が決める項目と、書き方の分からない値は受け付けない。
fn check_info_plist(values: &serde_json::Map<String, serde_json::Value>) -> Result<()> {
	use serde_json::Value;

	for (key, value) in values {
		ensure!(
			!key.is_empty()
				&& key.bytes().all(|c| c.is_ascii_alphanumeric())
				&& !key.starts_with("CFBundle"),
			"infoPlist に {key} は指定できません。NSCameraUsageDescription のような項目を指定してください"
		);
		let text = |value: &Value| value.as_str().is_some_and(|text| !text.trim().is_empty());
		let valid = match value {
			Value::Bool(_) => true,
			Value::Array(items) => !items.is_empty() && items.iter().all(text),
			other => text(other),
		};

		ensure!(
			valid,
			"infoPlist の {key} は、文字列、真偽値、文字列の配列のどれかで指定してください"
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
			"dev.velix.shell" | "dev.velix.shell.macos"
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

	/// 位置の API と明示的な指定が両方あるときにのみ Android の許可を有効化する。
	#[test]
	fn location_permission_requires_both() {
		let wants = velix_compiler::NativeFeatures {
			location: true,
			..Default::default()
		};
		let selected = Config::parse(
			"export default {appId: 'app.sample.position',
			permissions: { location: 'approximate' }}",
		)
		.unwrap();

		assert!(!Config::default().features(wants).location);
		assert!(!selected.features(Default::default()).location);
		assert!(selected.features(wants).location);
	}

	/// 不正な識別子、設定ミスや秘密情報を含み得る追加項目は通さない。
	#[test]
	fn invalid_values() {
		for item in [
			"permissions: { location: 'approximate' }",
			"appId: 'dev.velix.app.local', permissions: { location: 'approximate' }",
			"appId: 'app.sample', permissions: { location: 'precise' }",
			"appId: 'app.sample', permissions: { background: true }",
			"appId: 'application'",
			"appId: 'a..b'",
			"appId: 'dev.velix.shell'",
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
		] {
			assert!(
				Config::parse(&format!("export default {{ {item} }}")).is_err(),
				"{item}"
			);
		}
	}
}
