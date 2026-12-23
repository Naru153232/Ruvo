//! 開発環境の検出を、同じ構成の空のフォルダーで確認する。

use std::fs;
use std::path::Path;

use tempfile::TempDir;
use velix_android_package::{Abi, AndroidSdk, PackageError};

/// 空のファイルを、親のフォルダーごと作る。
fn touch(root: &Path, path: &str) {
	let path = root.join(path);

	fs::create_dir_all(path.parent().unwrap()).unwrap();
	fs::write(path, "").unwrap();
}

/// 複数のバージョンが入った SDK を作る。
fn sdk() -> TempDir {
	let folder = tempfile::tempdir().unwrap();
	let suffix = std::env::consts::EXE_SUFFIX;

	for version in ["9.0.0", "36.0.0", "36.1.0", "37.0.0-rc1"] {
		touch(
			folder.path(),
			&format!("build-tools/{version}/zipalign{suffix}"),
		);
	}

	// 36-ext18 は拡張版、99 は途中までしか入っていないもの。
	for name in [
		"android-9",
		"android-36",
		"android-37.0",
		"android-36-ext18",
	] {
		touch(folder.path(), &format!("platforms/{name}/android.jar"));
	}

	fs::create_dir_all(folder.path().join("platforms/android-99")).unwrap();

	for version in ["27.0.1", "28.2.3"] {
		let ndk = format!("ndk/{version}");

		touch(
			folder.path(),
			&format!("{ndk}/toolchains/llvm/prebuilt/test-host/bin/clang{suffix}"),
		);
		let revision = format!("Pkg.Desc = Android NDK\nPkg.Revision = {version}\n");

		fs::write(folder.path().join(ndk).join("source.properties"), revision).unwrap();
	}

	folder
}

/// 数字として比べて一番新しい安定版を選ぶ。
#[test]
fn picks_the_newest_stable_versions() {
	let folder = sdk();
	let sdk = AndroidSdk::open(folder.path(), None, None).unwrap();

	assert!(sdk.ndk().ends_with("ndk/28.2.3"));
	let fingerprint = sdk.fingerprint();

	assert!(fingerprint.contains("platform=[37, 0]"), "{fingerprint}");
	assert!(
		fingerprint.contains("build-tools=[36, 1, 0]"),
		"{fingerprint}"
	);
	assert!(fingerprint.contains("ndk=28.2.3"), "{fingerprint}");
}

/// リンカーと C コンパイラーに、最低 API レベル付きの clang を使う。
#[test]
fn configures_cargo() {
	let folder = sdk();
	let ndk = folder.path().join("ndk/27.0.1");
	let sdk = AndroidSdk::open(folder.path(), Some(ndk.clone()), None).unwrap();
	let env = sdk.cargo_env(Abi::Arm64);
	let get = |name: &str| {
		let value = env
			.iter()
			.find(|(key, _)| key == name)
			.map(|(_, value)| value);

		value.unwrap_or_else(|| panic!("{name}")).to_str().unwrap()
	};
	let linker = Path::new(get("CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER"));

	assert!(linker.starts_with(&ndk));
	assert_eq!(linker.file_stem().unwrap(), "aarch64-linux-android26-clang");
	assert_eq!(Path::new(get("CC_aarch64_linux_android")), linker);
	assert!(get("BINDGEN_EXTRA_CLANG_ARGS_aarch64_linux_android").contains("sysroot"));
}

/// 足りないものと、入れ方を伝える。
#[test]
fn explains_what_is_missing() {
	let folder = sdk();

	fs::remove_dir_all(folder.path().join("build-tools/36.0.0")).unwrap();
	fs::remove_dir_all(folder.path().join("build-tools/36.1.0")).unwrap();
	let error = AndroidSdk::open(folder.path(), None, None).unwrap_err();

	assert!(matches!(error, PackageError::Missing { .. }));
	assert!(error.to_string().contains("sdkmanager"), "{error}");
}

/// 端末が返す CPU の名前を、改行が付いていても読む。
#[test]
fn reads_device_abis() {
	assert_eq!(Abi::from_device("arm64-v8a\n"), Some(Abi::Arm64));
	assert_eq!(Abi::from_device("x86_64"), Some(Abi::X86_64));
	assert_eq!(Abi::from_device("armeabi-v7a"), None);
}

/// JDK の更新でキャッシュ済みの Java コードを再利用しない。
#[test]
fn dex_cache_follows_jdk_version() {
	let folder = sdk();
	let jdk = folder.path().join("java");

	fs::create_dir(&jdk).unwrap();
	let sdk = AndroidSdk::open(folder.path(), None, Some(jdk.clone())).unwrap();

	fs::write(jdk.join("release"), "JAVA_VERSION=\"17.0.5\"\n").unwrap();
	let old = sdk.fingerprint();

	fs::write(jdk.join("release"), "JAVA_VERSION=\"21.0.3\"\n").unwrap();
	let new = sdk.fingerprint();

	assert!(old.contains("jdk=17.0.5"));
	assert!(new.contains("jdk=21.0.3"));
	assert_ne!(old, new);
}
