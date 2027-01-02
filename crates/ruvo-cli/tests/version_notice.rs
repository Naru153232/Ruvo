//! 開発版の `ruvo` が、起動・コンパイル・チェックの前に版を一度だけ示すことを確かめる。

use std::process::Command;

/// 空のフォルダーを対象に実行し、標準出力と標準エラーをまとめて返す。
fn output(args: &[&str]) -> String {
	let home = tempfile::tempdir().unwrap();
	let app = tempfile::tempdir().unwrap();
	let output = Command::new(env!("CARGO_BIN_EXE_ruvo"))
		.args(args)
		.current_dir(app.path())
		.env("RUVO_HOME", home.path())
		.env("RUVO_LANG", "ja")
		.env("RUVO_NO_UPDATE", "1")
		.env("RUVO_NO_INSTALL", "1")
		.output()
		.unwrap();

	String::from_utf8_lossy(&output.stdout).into_owned() + &String::from_utf8_lossy(&output.stderr)
}

/// テストの本体は開発版なので、版の文には `(dev` が入る。
#[test]
fn development_build_names_itself_once() {
	let notice = format!("ruvo {} を使用しています", env!("RUVO_VERSION_TEXT"));

	assert!(notice.contains("(dev"), "{notice}");

	for args in [&["check"][..], &["lint"], &["build", "web"], &["test"]] {
		let text = output(args);

		assert_eq!(text.matches(&notice).count(), 1, "{args:?}: {text}");
	}
}

/// JSON の出力と、アプリを扱わないコマンドには足さない。
#[test]
fn machine_output_and_other_commands_stay_quiet() {
	for args in [
		&["check", "--json"][..],
		&["lint", "--json"],
		&["build", "web", "--json"],
		&["test", "--json"],
		&["version"],
	] {
		let text = output(args);

		assert!(!text.contains("を使用しています"), "{args:?}: {text}");
	}
}
