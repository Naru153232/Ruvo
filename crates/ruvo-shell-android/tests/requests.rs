//! 画面の開閉と応答の順番を、Android に依存しない代役とデスクトップ JVM で検証する。

use std::path::{Path, PathBuf};
use std::process::Command;

/// JAVA_HOME があるときはその JDK を使う。
fn java_tool(name: &str) -> PathBuf {
	std::env::var_os("JAVA_HOME").map_or_else(
		|| PathBuf::from(name),
		|home| Path::new(&home).join("bin").join(name),
	)
}

/// 画面を開かずに Java を実行し、失敗時は原因を示す。
fn run(command: &mut Command) {
	let output = command.output().unwrap();

	assert!(
		output.status.success(),
		"{}{}",
		String::from_utf8_lossy(&output.stdout),
		String::from_utf8_lossy(&output.stderr)
	);
}

/// 実際の依頼管理部分を使い、OS の表示、JSON の読み取りとイベントループを代役にする。
#[test]
fn interruptions_complete_each_request_once() {
	let javac = java_tool("javac");

	if Command::new(&javac).arg("-version").output().is_err() {
		eprintln!("JDK がないので、画面の依頼管理の確認を飛ばします");
		return;
	}

	let classes = tempfile::tempdir().unwrap();
	let source = include_str!("../java/dev/ruvo/shell/SystemDialogs.java");
	let begin = source.find("private final RuvoView view;").unwrap();
	let end = source.find("private boolean isDark()").unwrap();
	let test = include_str!("requests/SystemDialogs.java.in")
		.replace("/* 依頼管理 */", &source[begin..end]);
	let file = classes.path().join("SystemDialogs.java");

	std::fs::write(&file, test).unwrap();
	run(Command::new(javac)
		.args([
			"-J-Djava.awt.headless=true",
			"-encoding",
			"UTF-8",
			"--release",
			"11",
			"-d",
		])
		.arg(classes.path())
		.arg(file)
		.arg("services/PendingActivity.java")
		.arg("tests/requests/PendingActivityTest.java"));

	for class in ["SystemDialogs", "PendingActivityTest"] {
		run(Command::new(java_tool("java"))
			.args(["-Djava.awt.headless=true", "-ea", "-cp"])
			.arg(classes.path())
			.arg(format!("dev.ruvo.shell.{class}")));
	}
}
