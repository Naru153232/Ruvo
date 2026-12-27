//! iOS と macOS のアプリに、Swift のライブラリと、Info.plist の設定を入れる。
//!
//! ライブラリの中身は、iOS の OS 固有の機能 (連絡先、カレンダー、写真、センサー、
//! ライブアクティビティ、課金など) と、アプリのソースに書かれた Swift のコード。
//! アプリが使う SDK のモジュールに合わせて、Swift のファイルと利用目的の説明だけを選ぶ。
//! ライブラリは ruvo-native-apple が実行中に開く。署名はアプリ全体より前に行う。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use ruvo_compiler::NativeLanguage;

use crate::native::{self, NativeCode, reuse, swift};
use crate::package::{CompiledApp, escape};

/// Swift の機能が使える最も古い iOS。ActivityKit などの新しい API は弱く結び付ける。
const IOS_VERSION: &str = "15.0";
/// Swift のコードを含むアプリが使える最も古い macOS。async を OS の機能だけで動かせる。
const MACOS_VERSION: &str = "12.0";

/// 機能の名前と、その Swift のファイル、型の名前。
const MODULES: [(&str, &[&str], &str); 10] = [
	("contacts", &["Contacts.swift"], "ContactsModule"),
	("calendar", &["Calendar.swift"], "CalendarModule"),
	("photos", &["Photos.swift"], "PhotosModule"),
	("motion", &["Motion.swift"], "MotionModule"),
	(
		"liveActivities",
		&["LiveActivityAttributes.swift", "LiveActivities.swift"],
		"LiveActivitiesModule",
	),
	("purchases", &["Purchases.swift"], "PurchasesModule"),
	("review", &["Review.swift"], "ReviewModule"),
	("system", &["System.swift"], "SystemModule"),
	("background", &["Background.swift"], "BackgroundModule"),
	("push", &["Push.swift"], "PushModule"),
];

/// 使う機能があれば、ライブラリを作って署名し、Info.plist に申告を書く。
pub(super) fn add(
	source: &Path,
	data: &CompiledApp,
	app: &Path,
	plist: &Path,
	macos: bool,
	device: bool,
) -> Result<()> {
	let names: Vec<&str> = data
		.native
		.names()
		.into_iter()
		// macOS で動くのはバックグラウンド処理、端末の状態、写真と、絵柄とガラスの板だけ。
		.filter(|name| {
			!macos
				|| matches!(
					*name,
					"background" | "system" | "photos" | "glassPanel" | "symbol"
				)
		})
		.collect();
	let has_code = data.code.is_some_and(uses_swift);

	if !names.is_empty() || has_code {
		install(
			source,
			&names,
			data.code,
			device.then_some(data),
			app,
			macos,
		)?;
	}

	if !macos {
		for (key, value) in plist_values(data.identifier, &names) {
			set(plist, key, &value)?;
		}
	}

	for (key, value) in data.info_plist {
		set(plist, key, value)?;
	}

	Ok(())
}

/// アプリの Swift のコードがあるか。
fn uses_swift(code: &NativeCode) -> bool {
	!code.sources(&[NativeLanguage::Swift]).is_empty()
}

/// 開発用のアプリを複製し、アプリの Swift のコードを入れて署名し直す。
///
/// 使わないなら None を返し、共用のアプリをそのまま使う。
pub(super) fn develop(
	source: &Path,
	artifact: &Path,
	code: &NativeCode,
	macos: bool,
) -> Result<Option<PathBuf>> {
	let extra = if macos {
		&code.macos_info_plist
	} else {
		&code.ios_info_plist
	};
	let compiles = uses_swift(code) || (macos && code.background);

	// 設定の項目だけでも、書き込んだ専用の開発用アプリを作る。
	if !compiles && extra.is_empty() {
		return Ok(None);
	}

	let platform = if macos { "macos" } else { "ios" };
	let folder = code.cached(platform, &[NativeLanguage::Swift], artifact, |stage| {
		let app = stage.join("Ruvo.app");
		let names: &[&str] = if macos && code.background {
			&["background"]
		} else {
			&[]
		};
		let plist = if macos {
			app.join("Contents/Info.plist")
		} else {
			app.join("Info.plist")
		};

		crate::cache::copy_artifact(artifact, &app)?;
		if compiles {
			install(source, names, Some(code), None, &app, macos)?;
		}

		for (key, value) in extra {
			set(&plist, key, value)?;
		}

		super::apple::sign(&app)
	})?;

	Ok(Some(folder.join("Ruvo.app")))
}

/// Info.plist の項目を一つ書く。
fn set(plist: &Path, key: &str, value: &Value) -> Result<()> {
	let mut command = Command::new("plutil");

	command.args(["-replace", key]);

	// 単独の文字列と真偽値は、JSON の文書としては受け付けない plutil がある。
	match value {
		Value::String(text) => command.args(["-string", text]),
		Value::Bool(flag) => command.args(["-bool", if *flag { "YES" } else { "NO" }]),
		other => command.args(["-json", &other.to_string()]),
	};

	run(command.arg(plist))
}

/// ライブラリをアプリの Frameworks に作り、単独で署名する。実機向けなら `device` にアプリを渡す。
fn install(
	source: &Path,
	names: &[&str],
	code: Option<&NativeCode>,
	device: Option<&CompiledApp>,
	app: &Path,
	macos: bool,
) -> Result<()> {
	let folder = if macos {
		app.join("Contents/Frameworks")
	} else {
		app.join("Frameworks")
	};
	// App Store は Frameworks の直下の dylib を受け付けないので、実機向けは framework にする。
	let framework = folder.join("RuvoNative.framework");
	let library = if device.is_some() {
		framework.join("RuvoNative")
	} else {
		folder.join("libRuvoNative.dylib")
	};
	let work = tempfile::tempdir()?;
	let code = code.filter(|code| uses_swift(code));
	let sources = source.join("crates/ruvo-native-apple/swift");
	let mut constructors = Vec::new();
	let mut views = Vec::new();
	let mut files = Vec::new();
	// 同じ名前のファイルは一緒にコンパイルできないので、アプリのファイルと重ならない名前にする。
	let own = |name: &str| -> Result<PathBuf> {
		let copy = work.path().join(format!("_ruvo_{name}"));

		fs::copy(sources.join(name), &copy).with_context(|| format!("{name} does not exist"))?;
		Ok(copy)
	};

	files.push(own("Bridge.swift")?);

	for (module, list, kind) in MODULES.iter().filter(|(name, _, _)| names.contains(name)) {
		constructors.push(format!("{kind}()"));

		for file in *list {
			// macOS は UIKit がないので、別の実装を使う。
			let file = match (macos, *module) {
				(true, "system") => "MacSystem.swift",
				(true, "photos") => file,
				(true, _) => "MacBackground.swift",
				_ => file,
			};

			files.push(own(file)?);
		}
	}

	// タブバーは手続きを持たないので、部品の一覧にだけ加える。
	if names.contains(&"tabBar") {
		files.push(own("TabBar.swift")?);
		views.push("\"tabBar\": { RuvoTabBarBox() }".to_owned());
	}

	if names.contains(&"glassPanel") {
		files.push(own(if macos {
			"MacGlassPanel.swift"
		} else {
			"GlassPanel.swift"
		})?);
		views.push("\"glassPanel\": { RuvoGlassPanelBox() }".to_owned());
	}

	if names.contains(&"symbol") {
		files.push(own(if macos {
			"MacSymbol.swift"
		} else {
			"Symbol.swift"
		})?);
		views.push("\"symbol\": { RuvoSymbolBox() }".to_owned());
	}

	if let Some(code) = code {
		let adapters = work.path().join("_ruvo_Adapters.swift");

		constructors.extend(swift::constructors(code));
		views.extend(swift::views(code));
		fs::write(&adapters, swift::adapters(code))?;
		files.push(adapters);
		files.push(own("Ruvo.swift")?);
		files.extend(code.files(NativeLanguage::Swift));
	}

	let registry = work.path().join("_ruvo_Registry.swift");

	fs::write(&registry, registry_source(&constructors, &views))?;
	files.push(registry);
	fs::create_dir_all(library.parent().unwrap_or(&folder))?;
	compile(
		&files,
		macos,
		device.is_some(),
		names.contains(&"liveActivities"),
		&library,
	)?;

	if let Some(data) = device {
		fs::write(
			framework.join("Info.plist"),
			framework_info(data, "RuvoNative"),
		)?;
	}

	run(Command::new("codesign")
		.args(["--force", "--sign", "-"])
		.arg(if device.is_some() {
			&framework
		} else {
			&library
		}))
}

/// 組み込む機能の一覧を返す Swift の関数を作る。
fn registry_source(constructors: &[String], views: &[String]) -> String {
	let list: String = constructors
		.iter()
		.map(|item| format!("\t\t{item},\n"))
		.collect();

	// 空の辞書は `[:]` と書く。
	let views = if views.is_empty() {
		"[:]".to_owned()
	} else {
		format!("[\n\t\t{},\n\t]", views.join(",\n\t\t"))
	};

	format!(
		"// アプリが使う OS 固有の機能の一覧。CLI が作る。\n\
		 func ruvoModules() -> [NativeModule] {{\n\
		 \treturn [\n{list}\t]\n}}\n\n\
		 func ruvoViews() -> [String: () -> ViewBox] {{\n\
		 \treturn {views}\n}}\n"
	)
}

/// 実機向けの framework の説明。
pub(super) fn framework_info(data: &CompiledApp, name: &str) -> String {
	let identifier = format!("{}.{}", data.identifier, name.to_ascii_lowercase());
	let body: String = [
		("CFBundleIdentifier", identifier.as_str()),
		("CFBundleExecutable", name),
		("CFBundleName", name),
		("CFBundlePackageType", "FMWK"),
		("CFBundleInfoDictionaryVersion", "6.0"),
		("CFBundleShortVersionString", data.version),
		("CFBundleVersion", "1"),
		("MinimumOSVersion", IOS_VERSION),
	]
	.iter()
	.map(|(key, value)| format!("\t<key>{key}</key><string>{}</string>\n", escape(value)))
	.collect();

	format!(
		"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
		 <plist version=\"1.0\">\n<dict>\n{body}\
		 \t<key>CFBundleSupportedPlatforms</key><array><string>iPhoneOS</string></array>\n\
		 </dict>\n</plist>\n"
	)
}

/// この Mac、シミュレーター、実機のどれか向けのライブラリを作る。
fn compile(files: &[PathBuf], macos: bool, device: bool, live: bool, library: &Path) -> Result<()> {
	let arch = if cfg!(target_arch = "aarch64") {
		"arm64"
	} else {
		"x86_64"
	};
	let (sdk, target) = if macos {
		("macosx", format!("{arch}-apple-macos{MACOS_VERSION}"))
	} else if device {
		("iphoneos", format!("arm64-apple-ios{IOS_VERSION}"))
	} else {
		(
			"iphonesimulator",
			format!("{arch}-apple-ios{IOS_VERSION}-simulator"),
		)
	};
	let mut options: Vec<&str> = vec!["-O", "-target", &target, "-emit-library"];

	options.extend(["-parse-as-library", "-module-name", swift::MODULE]);

	if live {
		// iOS 16 より前の端末でも、ライブラリ全体は開けるようにする。
		options.extend(["-Xlinker", "-weak_framework", "-Xlinker", "ActivityKit"]);
	}

	if device {
		options.extend([
			"-Xlinker",
			"-install_name",
			"-Xlinker",
			"@rpath/RuvoNative.framework/RuvoNative",
		]);
	}

	let name = library.file_name().context("The library has no name")?;
	let folder = library
		.parent()
		.context("There is no place to put the library")?;
	let mut key = reuse::Key::new()?;

	key.apple(sdk)?;
	key.feed(options.join("\n"));
	key.feed(name.as_encoded_bytes());

	for file in files {
		key.file(file)?;
	}

	reuse::reuse("swift", key, folder, |stage| {
		let mut command = Command::new("xcrun");

		command
			.args(["--sdk", sdk, "swiftc"])
			.args(&options)
			.arg("-o")
			.arg(stage.join(name))
			.args(files);
		native::compile(&mut command, "Install Xcode")
	})
}

/// 機能ごとの OS への申告。利用目的の説明は permissions.rs が書く。
fn plist_values(identifier: &str, names: &[&str]) -> Vec<(&'static str, Value)> {
	let mut values = Vec::new();
	let mut modes = Vec::new();
	let has = |name: &str| names.contains(&name);

	if has("liveActivities") {
		values.push(("NSSupportsLiveActivities", json!(true)));
	}

	if has("background") {
		values.push((
			"BGTaskSchedulerPermittedIdentifiers",
			json!([
				format!("{identifier}.refresh"),
				format!("{identifier}.processing")
			]),
		));
		modes.push("fetch");
		modes.push("processing");
	}

	if has("push") {
		modes.push("remote-notification");
	}

	if !modes.is_empty() {
		values.push(("UIBackgroundModes", json!(modes)));
	}

	values
}

/// コマンドを実行し、失敗したら出力を示す。
fn run(command: &mut Command) -> Result<()> {
	let program = command.get_program().to_string_lossy().into_owned();
	let result = command
		.output()
		.with_context(|| format!("Cannot run {program}. Install Xcode"))?;

	ensure!(
		result.status.success(),
		"Could not build the library for OS features ({program}): {}",
		String::from_utf8_lossy(&result.stderr).trim()
	);
	Ok(())
}
