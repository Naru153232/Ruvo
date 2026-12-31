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

/// 本体と代役をまとめてコンパイルし、指定されたテストを画面なしで動かす。
fn check_java(folder: &Path, inputs: &[&Path], tests: &[&str]) {
	let javac = java_tool("javac");

	if Command::new(&javac).arg("-version").output().is_err() {
		eprintln!("JDK がないので、画面の依頼管理の確認を飛ばします");
		return;
	}

	run(Command::new(javac)
		.args([
			"-J-Djava.awt.headless=true",
			"-encoding",
			"UTF-8",
			"--release",
			"11",
			"-d",
		])
		.arg(folder)
		.args(inputs));

	for class in tests {
		run(Command::new(java_tool("java"))
			.args(["-Djava.awt.headless=true", "-ea", "-cp"])
			.arg(folder)
			.arg(format!("dev.ruvo.shell.{class}")));
	}
}

/// 実際の依頼管理部分を使い、OS の表示、JSON の読み取りとイベントループを代役にする。
#[test]
fn interruptions_complete_each_request_once() {
	let classes = tempfile::tempdir().unwrap();
	let source = include_str!("../java/dev/ruvo/shell/SystemDialogs.java");
	let begin = source.find("private final RuvoView view;").unwrap();
	let end = source.find("private boolean isDark()").unwrap();
	let test = include_str!("requests/SystemDialogs.java.in")
		.replace("/* 依頼管理 */", &source[begin..end]);
	let file = classes.path().join("SystemDialogs.java");

	std::fs::write(&file, test).unwrap();
	check_java(
		classes.path(),
		&[
			&file,
			Path::new("services/PendingActivity.java"),
			Path::new("tests/requests/PendingActivityTest.java"),
		],
		&["SystemDialogs", "PendingActivityTest"],
	);
}

/// PDF の切り替えと行の再利用で、古い通信と描画を取り消す。OS の表示や接続は使わない。
#[test]
fn discards_obsolete_pdf_downloads_and_rows() {
	let classes = tempfile::tempdir().unwrap();

	check_java(
		classes.path(),
		&[
			Path::new("pages/PdfJobs.java"),
			Path::new("tests/requests/PdfJobsTest.java"),
		],
		&["PdfJobsTest"],
	);
}
