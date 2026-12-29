//! 未対応の CSS を、アプリを起動しなくても CLI で気づけることを確かめる。

use std::fs;
use std::process::Command;

/// `check` は成功させたまま、読み込んだファイルと行を付けて警告する。
#[test]
#[ignore = "Node.js と packages/ruvo の開発依存が必要"]
fn check_warns_about_unsupported_css() {
	let tmp = tempfile::tempdir().unwrap();
	let root = tmp.path();

	fs::write(
		root.join("tsconfig.json"),
		r#"{"compilerOptions":{"strict":true,"types":[],"lib":["es2022"]}}"#,
	)
	.unwrap();
	fs::write(root.join("app.ts"), "import './app.css'; export default 1;").unwrap();
	fs::write(
		root.join("app.css"),
		"@import './base.css';\ntext {\n\tbackgroud-color: red;\n}\n",
	)
	.unwrap();
	fs::write(root.join("base.css"), "view::first-line { color: red; }\n").unwrap();

	// 訳の表に置き換えても、原文と同じ名前と候補を示す。
	for (language, label, hint) in [
		("ja", "警告", "次のプロパティではありませんか"),
		("en", "Warning", "Did you mean this property"),
		("de", "Warnung", "Meintest du diese Eigenschaft"),
	] {
		let out = Command::new(env!("CARGO_BIN_EXE_ruvo"))
			.current_dir(root)
			.env_remove("RUVO_SOURCE")
			.env("RUVO_LANG", language)
			.args(["check", "--entry", "app.ts"])
			.output()
			.unwrap();
		let text = String::from_utf8_lossy(&out.stderr);

		assert!(out.status.success(), "{text}");

		let warning = text
			.lines()
			.find(|line| line.contains(&format!("{label} app.css:3 ")))
			.unwrap_or_else(|| panic!("{text}"));

		assert!(warning.contains("backgroud-color"), "{text}");
		assert!(
			text.contains(&format!("{hint}: background-color")),
			"{text}"
		);
		assert!(text.contains(&format!("{label} base.css:1 ")), "{text}");
	}
}
