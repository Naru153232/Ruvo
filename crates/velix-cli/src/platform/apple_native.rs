//! iOS と macOS のアプリに、Swift のライブラリと、Info.plist の設定を入れる。
//!
//! ライブラリの中身は、iOS の OS 固有の機能 (連絡先、カレンダー、写真、センサー、
//! ライブアクティビティ、課金など) と、アプリのソースに書かれた Swift のコード。
//! アプリが使う SDK のモジュールに合わせて、Swift のファイルと利用目的の説明だけを選ぶ。
//! ライブラリは velix-native-apple が実行中に開く。署名はアプリ全体より前に行う。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use velix_compiler::NativeLanguage;

use crate::native::{self, NativeCode, swift};
use crate::package::CompiledApp;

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

/// 使う機能があれば、ライブラリを作って署名し、Info.plist に説明を書く。
pub(super) fn add(
	source: &Path,
	data: &CompiledApp,
	app: &Path,
	plist: &Path,
	macos: bool,
) -> Result<()> {
	let names: Vec<&str> = data
		.native
		.names()
		.into_iter()
		// macOS で動くのはバックグラウンド処理だけ。
		.filter(|name| !macos || *name == "background")
		.collect();
	let has_code = data.code.is_some_and(uses_swift);

	if !names.is_empty() || has_code {
		install(source, &names, data.code, app, macos)?;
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
	if !uses_swift(code) && !(macos && code.background) {
		return Ok(None);
	}

	let platform = if macos { "macos" } else { "ios" };
	let folder = code.cached(platform, &[NativeLanguage::Swift], artifact, |stage| {
		let app = stage.join("Velix.app");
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
		install(source, names, Some(code), &app, macos)?;

		for (key, value) in &code.info_plist {
			set(&plist, key, value)?;
		}

		super::apple::sign(&app)
	})?;

	Ok(Some(folder.join("Velix.app")))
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

/// ライブラリをアプリの Frameworks に作り、単独で署名する。
fn install(
	source: &Path,
	names: &[&str],
	code: Option<&NativeCode>,
	app: &Path,
	macos: bool,
) -> Result<()> {
	let folder = if macos {
		app.join("Contents/Frameworks")
	} else {
		app.join("Frameworks")
	};
	let library = folder.join("libVelixNative.dylib");
	let work = tempfile::tempdir()?;
	let code = code.filter(|code| uses_swift(code));
	let sources = source.join("crates/velix-native-apple/swift");
	let mut constructors = Vec::new();
	let mut files = Vec::new();
	// 同じ名前のファイルは一緒にコンパイルできないので、アプリのファイルと重ならない名前にする。
	let own = |name: &str| -> Result<PathBuf> {
		let copy = work.path().join(format!("_velix_{name}"));

		fs::copy(sources.join(name), &copy)
			.with_context(|| format!("{name} がありません"))?;
		Ok(copy)
	};

	files.push(own("Bridge.swift")?);

	for (_, list, kind) in MODULES.iter().filter(|(name, _, _)| names.contains(name)) {
		constructors.push(format!("{kind}()"));

		for file in *list {
			let file = if macos { "MacBackground.swift" } else { file };

			files.push(own(file)?);
		}
	}

	if let Some(code) = code {
		let adapters = work.path().join("_velix_Adapters.swift");

		constructors.extend(swift::constructors(code));
		fs::write(&adapters, swift::adapters(code))?;
		files.push(adapters);
		files.push(own("Velix.swift")?);
		files.extend(code.files(NativeLanguage::Swift));
	}

	let registry = work.path().join("_velix_Registry.swift");

	fs::write(&registry, registry_source(&constructors))?;
	files.push(registry);
	fs::create_dir_all(&folder)?;
	compile(&files, macos, names.contains(&"liveActivities"), &library)?;
	run(Command::new("codesign")
		.args(["--force", "--sign", "-"])
		.arg(&library))
}

/// 組み込む機能の一覧を返す Swift の関数を作る。
fn registry_source(constructors: &[String]) -> String {
	let list: String = constructors
		.iter()
		.map(|item| format!("\t\t{item},\n"))
		.collect();

	format!(
		"// アプリが使う OS 固有の機能の一覧。CLI が作る。\n\
		 func velixModules() -> [NativeModule] {{\n\
		 \treturn [\n{list}\t]\n}}\n"
	)
}

/// この Mac かシミュレーター向けのライブラリを作る。実機と配布用の署名は、まだ対応していない。
fn compile(files: &[PathBuf], macos: bool, live: bool, library: &Path) -> Result<()> {
	let arch = if cfg!(target_arch = "aarch64") {
		"arm64"
	} else {
		"x86_64"
	};
	let (sdk, target) = if macos {
		("macosx", format!("{arch}-apple-macos{MACOS_VERSION}"))
	} else {
		(
			"iphonesimulator",
			format!("{arch}-apple-ios{IOS_VERSION}-simulator"),
		)
	};
	let mut command = Command::new("xcrun");

	command
		.args(["--sdk", sdk, "swiftc", "-O", "-target", &target])
		.args(["-emit-library", "-parse-as-library"])
		.args(["-module-name", swift::MODULE]);

	if live {
		// iOS 16 より前の端末でも、ライブラリ全体は開けるようにする。
		command.args(["-Xlinker", "-weak_framework", "-Xlinker", "ActivityKit"]);
	}

	command.arg("-o").arg(library).args(files);
	native::compile(&mut command, "Xcode をインストールしてください")
}

/// 機能ごとの利用目的の説明と、OS への申告。文はアプリ共通の既定値。
fn plist_values(identifier: &str, names: &[&str]) -> Vec<(&'static str, Value)> {
	let mut values = Vec::new();
	let mut modes = Vec::new();
	let has = |name: &str| names.contains(&name);

	if has("contacts") {
		values.push((
			"NSContactsUsageDescription",
			json!("連絡先を選んだり、保存したりするために使います。"),
		));
	}

	if has("calendar") {
		let event = json!("予定の確認と追加のために、カレンダーを使います。");
		let reminder = json!("リマインダーの確認と追加のために使います。");

		values.push(("NSCalendarsUsageDescription", event.clone()));
		values.push(("NSCalendarsFullAccessUsageDescription", event.clone()));
		values.push(("NSCalendarsWriteOnlyAccessUsageDescription", event));
		values.push(("NSRemindersUsageDescription", reminder.clone()));
		values.push(("NSRemindersFullAccessUsageDescription", reminder));
	}

	if has("photos") {
		values.push((
			"NSPhotoLibraryUsageDescription",
			json!("写真を選んだり、保存したりするために使います。"),
		));
		values.push((
			"NSPhotoLibraryAddUsageDescription",
			json!("作った画像を写真に保存するために使います。"),
		));
	}

	if has("motion") {
		values.push((
			"NSMotionUsageDescription",
			json!("歩数や動きを表示するために使います。"),
		));
	}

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
