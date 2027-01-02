//! エンドユーザーと同じ CLI 経由で、雛形・入力検証・診断の契約を確かめる。

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

/// ユーザーの設定を使わず、一時ディレクトリで CLI を実行する。
fn run(dir: &Path, args: &[&str]) -> Output {
	Command::new(env!("CARGO_BIN_EXE_ruvo"))
		.current_dir(dir)
		.env_remove("RUVO_SOURCE")
		.env("RUVO_LANG", "ja")
		// テストはネットワークを使わないので、npm の依存は入れない。
		.env("RUVO_NO_INSTALL", "1")
		.args(args)
		.output()
		.expect("CLI を起動できません")
}

/// 雛形はリポジトリの外でも型情報を参照でき、二度目にユーザーの編集を上書きしない。
#[test]
fn template_is_portable_and_never_overwritten() {
	let tmp = tempfile::tempdir().unwrap();
	let root = tmp.path().join("my-app");
	let output = run(tmp.path(), &["init", "my-app"]);

	assert!(output.status.success(), "{:?}", output.stderr);

	for file in [
		"src/App.tsx",
		"src/App.module.css",
		"src/assets/logo.svg",
		"src/assets/mascot.svg",
	] {
		assert!(root.join(file).is_file(), "{file}");
	}

	let tsconfig = fs::read_to_string(root.join("tsconfig.json")).unwrap();

	assert!(!tsconfig.contains("../"));
	let config: serde_json::Value = serde_json::from_str(&tsconfig).unwrap();

	assert_eq!(config["compilerOptions"]["strict"], true);
	assert_eq!(config["compilerOptions"]["resolveJsonModule"], true);
	assert!(!root.join("src/ruvo.d.ts").exists());
	let app = root.join("src/App.tsx");

	assert!(
		fs::read_to_string(&app)
			.unwrap()
			.contains("ウェブサイトを開く")
	);
	fs::write(&app, "編集済み").unwrap();
	assert!(!run(tmp.path(), &["init", "my-app"]).status.success());
	assert_eq!(fs::read_to_string(app).unwrap(), "編集済み");
}

/// 名前を渡した init はフォルダーを作り、そこに最小の画面を置く。
#[test]
fn init_with_name_creates_the_folder() {
	let tmp = tempfile::tempdir().unwrap();
	let output = run(tmp.path(), &["init", "test_ruvo_app"]);

	assert!(output.status.success(), "{output:?}");
	let app = fs::read_to_string(tmp.path().join("test_ruvo_app/src/App.tsx")).unwrap();

	assert!(app.contains("Hello Ruvo"));
}

/// 画面名や版は共通のまま、ID を使う対象にだけ、フォルダー名から作った ID を置く。
#[test]
fn template_separates_platform_ids_and_keeps_public_settings_empty() {
	let tmp = tempfile::tempdir().unwrap();
	let output = run(tmp.path(), &["init", "7-Snow_Day"]);

	assert!(output.status.success(), "{output:?}");
	let path = tmp.path().join("7-Snow_Day/ruvo.config.ts");
	let source = fs::read_to_string(path).unwrap();
	let config = ruvo_compiler::parse_config(&source).unwrap();

	assert!(config.get("appId").is_none());
	assert_eq!(config["name"], "7-Snow_Day");
	assert_eq!(config["version"], "0.1.0");
	assert_eq!(config["buildNumber"], 1);
	assert_eq!(config["entry"], "src/index.ts");
	assert_eq!(config["publicEnv"], serde_json::json!([]));
	assert_eq!(config["secretEnv"], serde_json::json!([]));
	assert_eq!(config["web"], serde_json::json!({}));

	for section in ["ios", "android", "macos", "windows", "linux"] {
		assert_eq!(
			config[section],
			serde_json::json!({"appId": "com.ruvo.app7snowday"}),
			"{section}"
		);
	}
}

/// 表示言語が日本語でなければ、雛形の画面も英語にする。
#[test]
fn template_follows_the_language() {
	let tmp = tempfile::tempdir().unwrap();
	let output = Command::new(env!("CARGO_BIN_EXE_ruvo"))
		.current_dir(tmp.path())
		.env_remove("RUVO_SOURCE")
		.env("RUVO_LANG", "en")
		.args(["init", "my-app"])
		.output()
		.expect("CLI を起動できません");

	assert!(output.status.success(), "{output:?}");
	let read = |file: &str| fs::read_to_string(tmp.path().join("my-app").join(file)).unwrap();

	assert_eq!(read("src/App.tsx"), include_str!("../template/App.tsx"));

	for file in ["src/App.tsx", "src/App.module.css", "ruvo.config.ts"] {
		assert!(read(file).is_ascii(), "{file}");
	}
}

/// 設定の説明はすべて訳し、設定値やコメントにしたコード例は言語を変えても同じにする。
fn check_config_translation(code: &str, settings: &str) {
	let original = include_str!("../template/ruvo.config.ts")
		.replace("$title", "my-app")
		.replace("$id", "myapp");

	for (source, translated) in original.lines().zip(settings.lines()) {
		if source.trim_start().starts_with("// ") && source.ends_with('.') {
			assert_ne!(source, translated, "{code}: {source}");
		} else {
			assert_eq!(source, translated, "{code}");
		}
	}

	assert_eq!(original.lines().count(), settings.lines().count(), "{code}");
}

/// 雛形の文は、対応しているどの言語にも訳される。コンポーネント名とコードは変えない。
#[test]
fn template_is_translated_into_every_language() {
	let original = include_str!("../template/App.tsx");

	for code in [
		"ja", "zh-CN", "zh-TW", "ko", "es", "fr", "de", "pt", "ru", "it", "hi", "id", "vi", "th",
		"tr", "ar",
	] {
		let tmp = tempfile::tempdir().unwrap();
		let output = Command::new(env!("CARGO_BIN_EXE_ruvo"))
			.current_dir(tmp.path())
			.env_remove("RUVO_SOURCE")
			.env("RUVO_LANG", code)
			.env("RUVO_NO_INSTALL", "1")
			.args(["init", "my-app"])
			.output()
			.expect("CLI を起動できません");

		assert!(output.status.success(), "{code}: {output:?}");
		let read = |file: &str| fs::read_to_string(tmp.path().join("my-app").join(file)).unwrap();

		for (file, english) in [
			("src/App.tsx", "Open the website"),
			("src/App.module.css", "On a short screen"),
		] {
			assert!(!read(file).contains(english), "{code}: {file}");
		}

		check_config_translation(code, &read("ruvo.config.ts"));
		let app = read("src/App.tsx");

		assert_eq!(app.lines().count(), original.lines().count(), "{code}");
		assert_eq!(
			app.matches('<').count(),
			original.matches('<').count(),
			"{code}"
		);
	}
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
		assert!(!run(tmp.path(), &["init", name]).status.success(), "{name}");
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
	let settings = root.join("ruvo.config.ts");
	let existing = r#"export default { appId: "org.example.custom" };"#;

	fs::write(&settings, existing).unwrap();
	fs::write(root.join(".gitignore"), "custom\n").unwrap();
	fs::write(root.join("notes.txt"), "手元のメモ").unwrap();
	let first = run(root, &["init"]);

	assert!(first.status.success(), "{first:?}");
	assert!(root.join("src/App.tsx").is_file());
	assert_eq!(fs::read_to_string(settings).unwrap(), existing);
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
	assert!(!root.join("node_modules").exists());
	assert!(!root.join("tsconfig.json").exists());
}

/// 実行環境や通信が必要になる前に、設定とオプションの矛盾を指摘する。
#[test]
fn configuration_precedes_launch() {
	let tmp = tempfile::tempdir().unwrap();
	let root = tmp.path();

	fs::write(
		root.join("ruvo.config.ts"),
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

/// RUVO_NO_INSTALL のときは、init も依存を package.json に書くだけにする。
#[test]
fn init_leaves_installation_to_npm() {
	let tmp = tempfile::tempdir().unwrap();
	let root = tmp.path();

	assert!(run(root, &["init"]).status.success());
	assert!(!root.join("node_modules").exists());
	let package: serde_json::Value =
		serde_json::from_str(&fs::read_to_string(root.join("package.json")).unwrap()).unwrap();

	// SDK は CLI と同じ版。開発機の場所は残さない。
	let spec = format!("npm:@ruvodev/core@{}", env!("CARGO_PKG_VERSION"));

	assert_eq!(package["dependencies"]["ruvo"], spec);
	assert_eq!(package["ruvoSdk"], "cli");
}

/// Ruvo のアプリではない場所は、update で変えない。
#[test]
fn update_rejects_other_folders() {
	let tmp = tempfile::tempdir().unwrap();

	assert!(!run(tmp.path(), &["update"]).status.success());
}

/// 検査は書き込まず、整形は複数回実行しても結果が変わらない。構文エラー時は一括で中止する。
#[test]
#[ignore = "Node.js と packages/ruvo の開発依存が必要"]
fn format_is_idempotent() {
	let tmp = tempfile::tempdir().unwrap();
	let root = tmp.path();

	fs::create_dir(root.join("src")).unwrap();
	let file = root.join("src/a.ts");
	let broken = root.join("src/b.ts");
	let source = "export const label='a  b'\n";

	fs::write(&file, source).unwrap();
	assert!(!run(root, &["format", "--check"]).status.success());
	assert_eq!(fs::read_to_string(&file).unwrap(), source);
	fs::write(&broken, "const =").unwrap();
	assert!(!run(root, &["format"]).status.success());
	assert_eq!(fs::read_to_string(&file).unwrap(), source);
	fs::remove_file(broken).unwrap();
	#[cfg(unix)]
	let outside = {
		let other = root.join("outside.ts");

		fs::write(&other, source).unwrap();
		std::os::unix::fs::symlink(&other, root.join("src/link.ts")).unwrap();
		other
	};
	let output = run(root, &["format"]);

	assert!(output.status.success(), "{output:?}");
	assert_eq!(
		fs::read_to_string(&file).unwrap(),
		"export const label = 'a  b';\n"
	);
	assert!(run(root, &["format", "--check"]).status.success());
	#[cfg(unix)]
	assert_eq!(fs::read_to_string(outside).unwrap(), source);
}
