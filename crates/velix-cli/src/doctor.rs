//! 開発環境を変更せずに、対象 OS に必要なツールと SDK を診断する。

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Result, ensure};
use serde_json::json;

use crate::platform::Platform;
use crate::project::has_typescript;

/// 診断コマンドの実行可否と終了コードを調べる。
fn available(program: &str, args: &[&str]) -> bool {
	Command::new(program)
		.args(args)
		.output()
		.is_ok_and(|out| out.status.success())
}

/// ユーザー指定の SDK を優先し、未指定時は OS 標準のパスを利用する。
pub fn android_home() -> Option<PathBuf> {
	env::var_os("ANDROID_HOME")
		.or_else(|| env::var_os("ANDROID_SDK_ROOT"))
		.filter(|path| !path.is_empty())
		.map(PathBuf::from)
		.or_else(|| {
			if cfg!(windows) {
				Some(PathBuf::from(env::var_os("LOCALAPPDATA")?).join("Android/Sdk"))
			} else {
				let path = if cfg!(target_os = "macos") {
					"Library/Android/sdk"
				} else {
					"Android/Sdk"
				};

				Some(PathBuf::from(env::var_os("HOME")?).join(path))
			}
		})
}

/// SDK ディレクトリにインストール済みのツールがあるか調べる。
fn android_checks(checks: &mut Vec<(&str, bool, &str)>, source: &Path) {
	let root = android_home().unwrap_or_default();
	let adb = if cfg!(windows) {
		"platform-tools/adb.exe"
	} else {
		"platform-tools/adb"
	};
	let ndk = root.join("ndk").read_dir().is_ok_and(|mut items| {
		items.any(|entry| entry.is_ok_and(|e| e.path().join("source.properties").is_file()))
	});
	let abi = if cfg!(target_arch = "aarch64") {
		velix_android_package::Abi::Arm64
	} else {
		velix_android_package::Abi::X86_64
	};

	checks.extend([
		(
			"Rust / Android",
			rust_target(source, abi.rust_target()),
			"rustup target add で仮想端末の CPU 用の Android ターゲットを追加してください",
		),
		(
			"Android Emulator",
			crate::devices::avd_names().is_ok_and(|items| !items.is_empty()),
			"Android Studio の Device Manager で API 26 以上の仮想端末を作成してください",
		),
		(
			"Android build-tools",
			velix_android_package::AndroidSdk::find().is_ok(),
			"JDK、SDK platform、build-tools、NDK の場所とバージョンを確認してください",
		),
		(
			"Java",
			available("java", &["-version"]),
			"JDK を導入し JAVA_HOME を設定してください",
		),
		(
			"Android SDK / adb",
			root.join(adb).is_file(),
			"Android SDK の場所を ANDROID_HOME に指定してください",
		),
		(
			"Android NDK",
			ndk,
			"SDK Manager で NDK (Side by side) を追加してください",
		),
	]);
}

/// すべての項目を出力してから、足りないものがあれば失敗を返す。
pub fn run(source: &Path, platform: Option<Platform>, machine: bool) -> Result<()> {
	let mut checks = vec![
		(
			"Velix SDK",
			source.join("packages/velix/src/index.ts").is_file(),
			"VELIX_SOURCE を確認してください",
		),
		(
			"Rust",
			available("rustc", &["-V"]),
			"Rust の stable ツールチェーンを導入してください",
		),
		(
			"Cargo",
			available("cargo", &["-V"]),
			"Cargo の PATH を確認してください",
		),
		(
			"TypeScript",
			has_typescript(Path::new("."), source),
			"アプリで npm install を実行してください",
		),
	];
	let target = platform.unwrap_or(if cfg!(target_os = "macos") {
		Platform::Macos
	} else {
		Platform::Web
	});

	match target {
		Platform::Ios | Platform::Macos => {
			let sdk = if target == Platform::Ios {
				"iphonesimulator"
			} else {
				"macosx"
			};

			checks.push((
				"Apple SDK",
				available("xcrun", &["--sdk", sdk, "--show-sdk-path"]),
				"Mac で Xcode と対象 SDK を導入してください",
			));

			if target == Platform::Ios {
				let simulator = crate::devices::simulators().is_ok_and(|list| !list.is_empty());
				let target = if cfg!(target_arch = "aarch64") {
					"aarch64-apple-ios-sim"
				} else {
					"x86_64-apple-ios"
				};

				checks.push((
					"Rust / iOS",
					rust_target(source, target),
					"rustup target add でホスト CPU 用の iOS シミュレーターターゲットを追加してください",
				));
				checks.push((
					"iOS Simulator",
					simulator,
					"Xcode で iOS のシミュレーターを追加してください",
				));
			}
		}
		Platform::Android => android_checks(&mut checks, source),
		Platform::Web => checks.push((
			"WebAssembly",
			rust_target(source, "wasm32-unknown-unknown"),
			"rustup target add wasm32-unknown-unknown を実行してください",
		)),
		Platform::Linux | Platform::Windows => checks.push((
			"OS",
			target.name() == env::consts::OS,
			"対象の OS で診断してください",
		)),
		Platform::Headless => {}
	}

	if machine {
		let rows: Vec<_> = checks
			.iter()
			.map(|(tool, ok, hint)| json!({"name":tool,"ok":ok,"hint":if *ok { "" } else { hint }}))
			.collect();

		println!("{}", json!({"target":target.name(),"checks":rows}));
	} else {
		println!("Velix Doctor • {}", target.name());

		for (tool, ok, hint) in &checks {
			if *ok {
				println!("✓ {tool}");
			} else {
				println!("✗ {tool}  {hint}");
			}
		}
	}

	ensure!(
		checks.iter().all(|(_, ok, _)| *ok),
		"不足している開発ツールを確認してください"
	);
	Ok(())
}

/// rustup を使っていない環境でも標準ライブラリの存在を検出する。
/// ホストのビルドと同じ版を調べるため、`source` の場所で rustc を呼ぶ。
fn rust_target(source: &Path, target: &str) -> bool {
	Command::new("rustc")
		.args(["--target", target, "--print", "target-libdir"])
		.current_dir(source)
		.output()
		.is_ok_and(|out| {
			out.status.success() && Path::new(String::from_utf8_lossy(&out.stdout).trim()).is_dir()
		})
}
