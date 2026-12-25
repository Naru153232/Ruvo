//! 濁点キーの Java を、デスクトップの JVM で動かす。

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// JDK のコマンドの場所を返す。`JAVA_HOME` がなければ `PATH` から探す。
fn java_tool(name: &str) -> PathBuf {
	std::env::var_os("JAVA_HOME").map_or_else(
		|| PathBuf::from(name),
		|home| Path::new(&home).join("bin").join(name),
	)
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

/// 記号は次に押したキーにだけ付き、先のキーを離しても消えない。
#[test]
fn keeps_the_accent_until_the_composed_key_is_released() {
	let shell = Path::new(env!("CARGO_MANIFEST_DIR"));
	let javac = java_tool("javac");
	let found = Command::new(&javac)
		.arg("-version")
		.stdout(Stdio::null())
		.stderr(Stdio::null())
		.status();

	if found.is_err() {
		eprintln!("JDK がないので、濁点キーの確認を飛ばします");
		return;
	}

	let classes = tempfile::tempdir().unwrap();

	run(Command::new(javac)
		.args(["-encoding", "UTF-8", "-d"])
		.arg(classes.path())
		.arg(shell.join("java/dev/velix/shell/DeadKeys.java"))
		.arg(shell.join("tests/deadkeys/DeadKeysTest.java")));
	run(Command::new(java_tool("java"))
		.arg("-Dstderr.encoding=UTF-8")
		.arg("-cp")
		.arg(classes.path())
		.arg("dev.velix.shell.DeadKeysTest"));
}
