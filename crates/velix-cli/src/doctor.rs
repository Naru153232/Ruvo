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

/// ホストのビルドと同じ版を調べるため、ソースがあればその場所で版を表示させる。
fn available_at(source: &Path, program: &str) -> bool {
	let mut command = Command::new(program);

	if source.is_dir() {
		command.current_dir(source);
	}

	command
		.arg("-V")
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

/// 対象を指定しない診断で調べる順。Linux と Windows は、その OS でだけ調べる。
const TARGETS: &[Platform] = &[
	Platform::Macos,
	Platform::Ios,
	Platform::Android,
	Platform::Web,
	#[cfg(target_os = "linux")]
	Platform::Linux,
	#[cfg(windows)]
	Platform::Windows,
];

/// 1 件の検査結果。
struct Check {
	/// 必要とする対象。すべての対象に必要なものは `common`。
	target: &'static str,
	name: &'static str,
	ok: bool,
	/// false のものは、足りなくても診断を失敗にしない。
	required: bool,
	reason: &'static str,
	hint: &'static str,
}

impl Check {
	/// 足りないと開発できない項目を作る。
	fn new(
		target: &'static str,
		name: &'static str,
		ok: bool,
		reason: &'static str,
		hint: &'static str,
	) -> Self {
		Self {
			target,
			name,
			ok,
			required: true,
			reason,
			hint,
		}
	}
}

/// Apple の対象は macOS でだけ開発できる。
fn usable(target: Platform) -> bool {
	!matches!(target, Platform::Macos | Platform::Ios) || cfg!(target_os = "macos")
}

/// どの対象にも必要なツールを調べる。TypeScript はアプリ側を先に探す。
fn common_checks(root: &Path, source: &Path) -> Vec<Check> {
	vec![
		Check::new(
			"common",
			"Velix SDK",
			source.join("packages/velix/src/index.ts").is_file(),
			"アプリが使う型と実行コードを含みます",
			"VELIX_SOURCE を確認してください",
		),
		Check::new(
			"common",
			"Rust",
			available_at(source, "rustc"),
			"開発ホストのコンパイルに使います",
			"Rust の stable ツールチェーンを導入してください",
		),
		Check::new(
			"common",
			"Cargo",
			available_at(source, "cargo"),
			"開発ホストのビルドに使います",
			"Cargo の PATH を確認してください",
		),
		Check::new(
			"common",
			"TypeScript",
			has_typescript(root, source),
			"check と build の型検査に使います",
			"アプリで npm install を実行してください",
		),
	]
}

/// Xcode の SDK を調べ、iOS はシミュレーターも調べる。
fn apple_checks(target: Platform, source: &Path) -> Vec<Check> {
	let name = target.name();
	let sdk = if target == Platform::Ios {
		"iphonesimulator"
	} else {
		"macosx"
	};
	let mut checks = vec![Check::new(
		name,
		"Apple SDK",
		available("xcrun", &["--sdk", sdk, "--show-sdk-path"]),
		"Apple の OS 向けのコンパイルに使います",
		"Mac で Xcode と対象 SDK を導入してください",
	)];

	if target != Platform::Ios {
		return checks;
	}

	let rust = if cfg!(target_arch = "aarch64") {
		"aarch64-apple-ios-sim"
	} else {
		"x86_64-apple-ios"
	};
	let simulator = crate::devices::simulators().is_ok_and(|list| !list.is_empty());

	checks.push(Check::new(
		name,
		"Rust / iOS",
		rust_target(source, rust),
		"シミュレーターの CPU 向けにコンパイルします",
		"Velix のソースの場所で rustup target add でホスト CPU 用の iOS シミュレーターターゲットを追加してください",
	));
	checks.push(Check::new(
		name,
		"iOS Simulator",
		simulator,
		"velix dev ios がアプリを起動する端末です",
		"Xcode で iOS のシミュレーターを追加してください",
	));

	checks
}

/// SDK ディレクトリにインストール済みのツールがあるか調べる。
fn android_checks(source: &Path) -> Vec<Check> {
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
	let check = |name, ok, reason, hint| Check::new("android", name, ok, reason, hint);

	vec![
		check(
			"Rust / Android",
			rust_target(source, abi.rust_target()),
			"仮想端末の CPU 向けにコンパイルします",
			"Velix のソースの場所で rustup target add で仮想端末の CPU 用の Android ターゲットを追加してください",
		),
		check(
			"Android Emulator",
			crate::devices::avd_names().is_ok_and(|items| !items.is_empty()),
			"velix dev android がアプリを起動する端末です",
			"Android Studio の Device Manager で API 26 以上の仮想端末を作成してください",
		),
		check(
			"Android build-tools",
			velix_android_package::AndroidSdk::find().is_ok(),
			"APK の作成と署名に使います",
			"JDK、SDK platform、build-tools、NDK の場所とバージョンを確認してください",
		),
		check(
			"Java",
			available("java", &["-version"]),
			"Android のホストの Java コードをコンパイルします",
			"JDK を導入し JAVA_HOME を設定してください",
		),
		check(
			"Android SDK / adb",
			root.join(adb).is_file(),
			"端末へのインストールと起動に使います",
			"Android SDK の場所を ANDROID_HOME に指定してください",
		),
		check(
			"Android NDK",
			ndk,
			"Rust のコードを Android 向けにリンクします",
			"SDK Manager で NDK (Side by side) を追加してください",
		),
	]
}

/// 開発画面を表示できるブラウザがインストールされているかを調べる。
fn has_browser() -> bool {
	if cfg!(target_os = "macos") {
		let apps = ["Safari", "Google Chrome", "Firefox", "Microsoft Edge"];
		let user = env::var_os("HOME").map(|home| PathBuf::from(home).join("Applications"));
		let folders: Vec<PathBuf> = user
			.into_iter()
			.chain([PathBuf::from("/Applications")])
			.collect();

		return folders.iter().any(|folder| {
			apps.iter()
				.any(|app| folder.join(format!("{app}.app")).is_dir())
		});
	}

	if cfg!(windows) {
		let programs = [
			"Google/Chrome/Application/chrome.exe",
			"Microsoft/Edge/Application/msedge.exe",
			"Mozilla Firefox/firefox.exe",
		];

		return ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"]
			.iter()
			.filter_map(env::var_os)
			.any(|folder| {
				programs
					.iter()
					.any(|program| Path::new(&folder).join(program).is_file())
			});
	}

	let names = [
		"google-chrome",
		"google-chrome-stable",
		"chromium",
		"chromium-browser",
		"firefox",
		"microsoft-edge",
	];

	env::var_os("PATH").is_some_and(|path| {
		env::split_paths(&path).any(|folder| names.iter().any(|name| folder.join(name).is_file()))
	})
}

/// Web は wasm の標準ライブラリを必須とし、ブラウザは案内だけにする。
fn web_checks(source: &Path) -> Vec<Check> {
	let browser = Check::new(
		"web",
		"Web Browser",
		has_browser(),
		"velix dev web の画面を表示します",
		"Chrome などのブラウザを導入してください。導入済みなら velix dev web --no-open の URL を開いてください",
	);

	vec![
		Check::new(
			"web",
			"WebAssembly",
			rust_target(source, "wasm32-unknown-unknown"),
			"Web 向けのホストは WebAssembly にコンパイルします",
			"Velix のソースの場所で rustup target add wasm32-unknown-unknown を実行してください",
		),
		Check {
			required: false,
			..browser
		},
	]
}

/// ウィンドウの接続部分は実行時に読み込むので、ビルドには C のコンパイラーだけを必須とする。
fn linux_checks() -> Vec<Check> {
	if !cfg!(target_os = "linux") {
		return vec![Check::new(
			"linux",
			"OS",
			false,
			"Linux のホストは Linux 上でだけビルドして動かせます",
			"この OS では使えません。Linux で診断してください",
		)];
	}

	let connected = ["WAYLAND_DISPLAY", "DISPLAY"]
		.iter()
		.any(|name| env::var_os(name).is_some_and(|value| !value.is_empty()));
	let screen = Check::new(
		"linux",
		"Wayland / X11",
		connected,
		"velix dev linux がウィンドウを表示します",
		"デスクトップにログインした端末で実行してください",
	);

	vec![
		Check::new(
			"linux",
			"C コンパイラー",
			available("cc", &["--version"]),
			"JavaScript のエンジン QuickJS をコンパイルします",
			"gcc か clang を導入してください。Debian と Ubuntu では build-essential に含まれます",
		),
		Check {
			required: false,
			..screen
		},
	]
}

/// Windows のホストは MSVC でビルドする。Windows 上での動作はまだ確認していない。
fn windows_checks() -> Vec<Check> {
	if !cfg!(windows) {
		return vec![Check::new(
			"windows",
			"OS",
			false,
			"Windows のホストは Windows 上でだけビルドして動かせます",
			"この OS では使えません。Windows で診断してください",
		)];
	}

	vec![Check::new(
		"windows",
		"MSVC と Windows SDK",
		available("where", &["link.exe"]) || env::var_os("VCINSTALLDIR").is_some(),
		"ホストと QuickJS を MSVC のリンカーでビルドします",
		"Visual Studio Build Tools の「C++ によるデスクトップ開発」を導入し、開発者用の端末で実行してください",
	)]
}

/// 1 つの対象に固有の項目を調べる。
fn target_checks(target: Platform, source: &Path) -> Vec<Check> {
	if !usable(target) {
		return vec![Check::new(
			target.name(),
			"OS",
			false,
			"Xcode と Apple の SDK は macOS だけで使えます",
			"この OS では使えません。Mac で診断してください",
		)];
	}

	match target {
		Platform::Ios | Platform::Macos => apple_checks(target, source),
		Platform::Android => android_checks(source),
		Platform::Web => web_checks(source),
		Platform::Linux => linux_checks(),
		Platform::Windows => windows_checks(),
		Platform::Headless => Vec::new(),
	}
}

/// 足りない項目を、理由と直し方を付けて表示する。
fn print_check(check: &Check) {
	if check.ok {
		println!("✓ {}", check.name);
		return;
	}

	let optional = if check.required { "" } else { "（任意）" };

	println!("✗ {}{optional}", check.name);
	println!("  理由: {}", check.reason);
	println!("  対処: {}", check.hint);
}

/// 作成直後の案内。この OS で使える対象の不足だけを表示し、失敗にはしない。
pub fn report_missing(root: &Path, source: &Path) {
	let mut checks = common_checks(root, source);

	for target in TARGETS.iter().copied().filter(|target| usable(*target)) {
		checks.extend(target_checks(target, source));
	}

	let mut heading = "";

	for check in checks.iter().filter(|check| !check.ok) {
		if check.target != heading {
			heading = check.target;
			println!("開発環境の不足 • {heading}");
		}

		print_check(check);
	}
}

/// すべての項目を出力してから、必要なものが足りなければ失敗を返す。
///
/// 対象を省略した場合はすべての対象を調べる。失敗にするのは共通の項目と、
/// この OS で標準の起動先 (Mac は macOS、ほかは Web) の不足だけとする。
pub fn run(source: &Path, platform: Option<Platform>, machine: bool) -> Result<()> {
	let host = crate::platform::host_platform();
	let targets = match platform {
		Some(target) => vec![target],
		None => TARGETS.to_vec(),
	};
	let mut checks = common_checks(Path::new("."), source);

	for target in targets {
		checks.extend(target_checks(target, source));
	}

	let title = platform.map_or("all", Platform::name);

	if machine {
		let rows: Vec<_> = checks
			.iter()
			.map(|check| {
				json!({
					"name": check.name,
					"target": check.target,
					"ok": check.ok,
					"required": check.required,
					"reason": check.reason,
					"hint": if check.ok { "" } else { check.hint },
				})
			})
			.collect();

		println!("{}", json!({"target": title, "checks": rows}));
	} else {
		println!("Velix Doctor • {title}");

		let mut heading = "common";

		for check in &checks {
			if check.target != heading {
				heading = check.target;
				println!("\n[{heading}]");
			}

			print_check(check);
		}
	}

	let failed = checks.iter().any(|check| {
		let counted = platform.is_some() || check.target == "common" || check.target == host.name();

		counted && check.required && !check.ok
	});

	ensure!(!failed, "不足している開発ツールを確認してください");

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
