//! ホストを Android 向けにビルドし、APK にまとめる。手で確認するときに使う。
//!
//! 使い方: `cargo run -p velix-android-package -- <arm64-v8a|x86_64> <出力先.apk>`

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::{env, fs};

use velix_android_package::{
	Abi, AndroidSdk, ApkInputs, LIBRARY_FILE, NativeLibrary, SHELL_PACKAGE,
};

/// 失敗したら理由を表示し、0 以外で終わる。
fn main() -> ExitCode {
	match run() {
		Ok(()) => ExitCode::SUCCESS,
		Err(error) => {
			eprintln!("{error}");
			ExitCode::FAILURE
		}
	}
}

/// 引数を読み、ビルドと APK の作成を続けて行う。
fn run() -> Result<(), Box<dyn Error>> {
	let arguments: Vec<String> = env::args().skip(1).collect();
	let [abi, output] = arguments.as_slice() else {
		return Err("使い方: velix-android-package <arm64-v8a|x86_64> <出力先.apk>".into());
	};
	let abi = Abi::from_device(abi).ok_or("CPU は arm64-v8a か x86_64 を指定してください")?;
	let sdk = AndroidSdk::find()?;

	let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
	let target_dir = root.join("target");
	let status = Command::new(env::var_os("CARGO").unwrap_or("cargo".into()))
		.current_dir(&root)
		.args(["build", "--release", "--lib", "--package", SHELL_PACKAGE])
		.args(["--target", abi.rust_target(), "--target-dir"])
		.arg(&target_dir)
		.envs(sdk.cargo_env(abi))
		.status()?;

	if !status.success() {
		return Err("ホストをビルドできませんでした".into());
	}

	let output = PathBuf::from(output);

	if let Some(folder) = output.parent() {
		fs::create_dir_all(folder)?;
	}

	let library = target_dir
		.join(abi.rust_target())
		.join("release")
		.join(LIBRARY_FILE);

	sdk.package(&ApkInputs {
		shell: &root.join("crates").join(SHELL_PACKAGE),
		libraries: &[NativeLibrary {
			abi,
			path: &library,
		}],
		output: &output,
	})?;
	println!("{}", output.display());
	Ok(())
}
