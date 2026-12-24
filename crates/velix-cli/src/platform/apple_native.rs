//! iOS の配布版に、OS 固有の機能 (連絡先、カレンダー、写真、センサー、ライブアクティビティ、
//! 課金など) の Swift のライブラリと、Info.plist の設定を入れる。
//!
//! アプリが使う SDK のモジュールに合わせて、Swift のファイルと OS への申告だけを選ぶ。
//! ライブラリは velix-native-apple が実行中に開く。署名はアプリ全体より前に行う。

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use crate::package::{CompiledApp, escape};

/// Swift の機能が使える最も古い iOS。ActivityKit などの新しい API は弱く結び付ける。
const IOS_VERSION: &str = "15.0";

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
	if macos || !data.native.any() {
		return Ok(());
	}

	let names = data.native.names();
	let swift = source.join("crates/velix-native-apple/swift");
	// App Store は Frameworks の直下の dylib を受け付けないので、実機向けは framework にする。
	let framework = app.join("Frameworks/VelixNative.framework");
	let library = if device {
		framework.join("VelixNative")
	} else {
		app.join("Frameworks/libVelixNative.dylib")
	};
	let work = tempfile::tempdir()?;
	let registry = work.path().join("Registry.swift");

	fs::write(&registry, registry_source(&names))?;
	compile(&swift, &registry, &names, &library, device)?;

	if device {
		fs::write(
			framework.join("Info.plist"),
			framework_info(data, "VelixNative"),
		)?;
	}

	run(Command::new("codesign")
		.args(["--force", "--sign", "-"])
		.arg(if device { &framework } else { &library }))?;

	for (key, value) in plist_values(data.identifier, &names) {
		run(Command::new("plutil")
			.args(["-replace", key, "-json", &value.to_string()])
			.arg(plist))?;
	}

	Ok(())
}

/// 組み込む機能の一覧を返す Swift の関数を作る。
fn registry_source(names: &[&str]) -> String {
	let list: Vec<String> = MODULES
		.iter()
		.filter(|(name, _, _)| names.contains(name))
		.map(|(_, _, kind)| format!("\t\t{kind}(),\n"))
		.collect();

	format!(
		"// アプリが使う OS 固有の機能の一覧。CLI が作る。\n\
		 func velixModules() -> [NativeModule] {{\n\
		 \treturn [\n{}\t]\n}}\n",
		list.concat()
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

/// シミュレーターか実機向けのライブラリを作る。
fn compile(
	swift: &Path,
	registry: &Path,
	names: &[&str],
	library: &Path,
	device: bool,
) -> Result<()> {
	let arch = if cfg!(target_arch = "aarch64") {
		"arm64"
	} else {
		"x86_64"
	};

	if let Some(folder) = library.parent() {
		fs::create_dir_all(folder)?;
	}

	let mut command = Command::new("xcrun");

	let (sdk, triple) = if device {
		("iphoneos", format!("arm64-apple-ios{IOS_VERSION}"))
	} else {
		(
			"iphonesimulator",
			format!("{arch}-apple-ios{IOS_VERSION}-simulator"),
		)
	};

	command
		.args(["--sdk", sdk, "swiftc", "-O", "-target"])
		.arg(triple)
		.args(["-emit-library", "-parse-as-library"])
		.args(["-module-name", "VelixNativeBridge"])
		// iOS 16 より前の端末でも、ライブラリ全体は開けるようにする。
		.args(["-Xlinker", "-weak_framework", "-Xlinker", "ActivityKit"])
		.arg("-o")
		.arg(library)
		.arg(swift.join("Bridge.swift"))
		.arg(registry);

	if device {
		command.args([
			"-Xlinker",
			"-install_name",
			"-Xlinker",
			"@rpath/VelixNative.framework/VelixNative",
		]);
	}

	for (_, files, _) in MODULES.iter().filter(|(name, _, _)| names.contains(name)) {
		for file in *files {
			command.arg(swift.join(file));
		}
	}

	run(&mut command)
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
		.with_context(|| format!("{program} を実行できません。Xcode をインストールしてください"))?;

	ensure!(
		result.status.success(),
		"OS 固有の機能のライブラリを作れませんでした（{program}）: {}",
		String::from_utf8_lossy(&result.stderr).trim()
	);
	Ok(())
}
