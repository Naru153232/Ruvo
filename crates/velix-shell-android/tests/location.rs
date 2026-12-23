//! 測位の Java を、Android の代役と一緒にデスクトップの JVM で動かす。

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// JDK のコマンドの場所を返す。`JAVA_HOME` がなければ `PATH` から探す。
fn java_tool(name: &str) -> PathBuf {
	std::env::var_os("JAVA_HOME").map_or_else(
		|| PathBuf::from(name),
		|home| Path::new(&home).join("bin").join(name),
	)
}

/// フォルダーの中の Java のファイルをすべて集める。
fn collect(folder: &Path, files: &mut Vec<PathBuf>) {
	for entry in std::fs::read_dir(folder).unwrap() {
		let path = entry.unwrap().path();

		if path.is_dir() {
			collect(&path, files);
		} else if path.extension().is_some_and(|name| name == "java") {
			files.push(path);
		}
	}
}

/// コマンドを実行し、成功しなければ出力を示して失敗する。
fn run(command: &mut Command) {
	let output = command.output().unwrap();

	assert!(
		output.status.success(),
		"{}{}",
		String::from_utf8_lossy(&output.stdout),
		String::from_utf8_lossy(&output.stderr)
	);
}

/// 許可、中止、時間切れが重なっても、古い座標を渡さず、測位を残さない。
#[test]
fn locates_once_and_cleans_up() {
	let shell = Path::new(env!("CARGO_MANIFEST_DIR"));
	let javac = java_tool("javac");
	let found = Command::new(&javac)
		.arg("-version")
		.stdout(Stdio::null())
		.stderr(Stdio::null())
		.status();

	if found.is_err() {
		eprintln!("JDK がないので、測位の確認を飛ばします");
		return;
	}

	let classes = tempfile::tempdir().unwrap();
	let mut files = vec![shell.join("location/ApproximateLocation.java")];

	collect(&shell.join("tests/location"), &mut files);

	run(Command::new(javac)
		.args(["-encoding", "UTF-8", "-d"])
		.arg(classes.path())
		.args(files));
	run(Command::new(java_tool("java"))
		.arg("-Dstderr.encoding=UTF-8")
		.arg("-cp")
		.arg(classes.path())
		.arg("dev.velix.shell.LocationTest"));
}
