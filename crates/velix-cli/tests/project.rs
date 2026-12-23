//! エンドユーザーと同じ CLI 経由で、雛形・入力検証・診断の契約を確かめる。

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

/// ユーザーの設定を使わず、一時ディレクトリで CLI を実行する。
fn run(dir: &Path, args: &[&str]) -> Output {
	Command::new(env!("CARGO_BIN_EXE_velix"))
		.current_dir(dir)
		.env_remove("VELIX_SOURCE")
		.args(args)
		.output()
		.expect("CLI を起動できません")
}

/// 雛形はリポジトリの外でも型情報を参照でき、二度目にユーザーの編集を上書きしない。
#[test]
fn template_is_portable_and_never_overwritten() {
	let tmp = tempfile::tempdir().unwrap();
	let root = tmp.path().join("my-app");
	let output = run(tmp.path(), &["create", "my-app"]);
	assert!(output.status.success(), "{:?}", output.stderr);
	for file in [
		"src/App.tsx",
		"src/App.css",
		"types/velix/index.ts",
		"types/velix/jsx-runtime.ts",
	] {
		assert!(root.join(file).is_file(), "{file}");
	}
	let tsconfig = fs::read_to_string(root.join("tsconfig.json")).unwrap();
	assert!(!tsconfig.contains("../"));
	let config: serde_json::Value = serde_json::from_str(&tsconfig).unwrap();
	assert_eq!(config["compilerOptions"]["strict"], true);
	assert_eq!(config["compilerOptions"]["resolveJsonModule"], true);
	let types = fs::read_to_string(root.join("src/velix.d.ts")).unwrap();
	for ext in ["png", "jpeg", "webp", "svg", "ttf", "otf"] {
		assert!(types.contains(&format!("*.{ext}")));
	}
	let app = root.join("src/App.tsx");
	assert_eq!(
		fs::read_to_string(&app).unwrap(),
		include_str!("../../../examples/counter/src/App.tsx")
	);
	fs::write(&app, "編集済み").unwrap();
	assert!(!run(tmp.path(), &["create", "my-app"]).status.success());
	assert_eq!(fs::read_to_string(app).unwrap(), "編集済み");
}

/// 不正なアプリ名はディレクトリ作成前に拒否する。
#[test]
fn reject_invalid_name() {
	let tmp = tempfile::tempdir().unwrap();
	for name in [
		"",
		"invalid name",
		".hidden",
		"NUL",
		"Lpt1",
		"my.app",
		"a\nb",
	] {
		assert!(
			!run(tmp.path(), &["create", name]).status.success(),
			"{name}"
		);
	}
	assert_eq!(tmp.path().read_dir().unwrap().count(), 0);
}

/// CI では終了コードと JSON の両方で不足項目を判断できる。
#[test]
fn doctor_reports_missing_sdk() {
	let tmp = tempfile::tempdir().unwrap();
	let out = run(
		tmp.path(),
		&["doctor", "headless", "--source", "missing", "--json"],
	);
	let body: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
	assert_eq!(body["target"], "headless");
	assert_eq!(body["checks"][0]["ok"], false);
	assert!(!out.status.success());
}

/// 型検査ツールが無くても、CSS や TSX の依存解決エラーは先に通知する。
#[test]
fn check_reports_source_location() {
	let tmp = tempfile::tempdir().unwrap();
	fs::write(tmp.path().join("tsconfig.json"), "{}").unwrap();
	fs::write(tmp.path().join("test.tsx"), "import './missing.css';").unwrap();
	let out = run(tmp.path(), &["check", "--entry", "test.tsx"]);
	assert!(!out.status.success());
	assert!(String::from_utf8_lossy(&out.stderr).contains("test.tsx:1:"));
}

/// 既存のフォルダで初期化しても、無関係なファイルと無視設定を変更しない。
#[test]
fn init_preserves_existing_files() {
	let tmp = tempfile::tempdir().unwrap();
	let root = tmp.path();
	fs::write(root.join(".gitignore"), "custom\n").unwrap();
	fs::write(root.join("notes.txt"), "手元のメモ").unwrap();
	let first = run(root, &["init"]);
	assert!(first.status.success(), "{first:?}");
	assert!(root.join("types/velix/config.ts").is_file());
	assert!(root.join("src/App.tsx").is_file());
	assert_eq!(
		fs::read_to_string(root.join(".gitignore")).unwrap(),
		"custom\n"
	);
	assert_eq!(
		fs::read_to_string(root.join("notes.txt")).unwrap(),
		"手元のメモ"
	);
	fs::write(root.join("src/App.tsx"), "編集後").unwrap();
	assert!(!run(root, &["init"]).status.success());
	assert_eq!(
		fs::read_to_string(root.join("src/App.tsx")).unwrap(),
		"編集後"
	);
}

/// 一部だけ雛形が作られてしまわないよう、衝突は最初に調べる。
#[test]
fn init_rejects_conflicts_before_writing() {
	let tmp = tempfile::tempdir().unwrap();
	let root = tmp.path();
	fs::write(root.join("package.json"), "{}").unwrap();
	assert!(!run(root, &["init"]).status.success());
	assert!(!root.join("src").exists());
	assert!(!root.join("types").exists());
	assert!(!root.join("tsconfig.json").exists());
}

/// 実行環境や通信が必要になる前に、設定とオプションの矛盾を指摘する。
#[test]
fn configuration_precedes_launch() {
	let tmp = tempfile::tempdir().unwrap();
	let root = tmp.path();
	fs::write(
		root.join("velix.config.ts"),
		"export default { platforms: ['web'] }",
	)
	.unwrap();
	for action in ["dev", "build"] {
		let rejected = run(root, &[action, "android"]);
		assert!(!rejected.status.success());
		assert!(String::from_utf8_lossy(&rejected.stderr).contains("platforms"));
	}
	assert!(
		!run(root, &["benchmark", "--iterations", "0"])
			.status
			.success()
	);
	assert!(
		!run(root, &["build", "web", "--format", "ipa"])
			.status
			.success()
	);
}
