//! Apple の部品の解放と写真の上限を、画面や写真ライブラリを使わず Swift で検証する。

#![cfg(target_os = "macos")]

use std::path::Path;
use std::process::Command;

/// macOS の SDK で実際の受け口と変換処理を組み、部品と写真の代役を渡す。
#[test]
fn releases_views_and_limits_selected_photos() {
	let root = Path::new(env!("CARGO_MANIFEST_DIR"));
	let folder = tempfile::tempdir().unwrap();
	let program = folder.path().join("resources");
	let output = Command::new("xcrun")
		.args(["--sdk", "macosx", "swiftc", "-parse-as-library", "-o"])
		.arg(&program)
		.arg(root.join("swift/Bridge.swift"))
		// アプリ自身の Swift を組み込むときも、同じ受け口が macOS で使えることを確かめる。
		.arg(root.join("swift/Ruvo.swift"))
		.arg(root.join("swift/Photos.swift"))
		.arg(root.join("tests/Resources.swift"))
		.output()
		.unwrap();

	assert!(
		output.status.success(),
		"{}",
		String::from_utf8_lossy(&output.stderr)
	);
	assert!(Command::new(program).status().unwrap().success());
}
