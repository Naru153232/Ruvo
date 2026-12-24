//! ホストのビルドに失敗した後の復旧と、`velix dev` の終了処理を確認する。
#![cfg(unix)]

use std::fs;
use std::net::TcpStream;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

/// 接続先と自分の番号を知らせ、終了させられるまで待つホスト。
const HOST: &str = r#"//! 終了処理の確認に使うホスト。
/// 接続先と番号を残して待つ。終了コードの指定があれば、すぐに終了する。
fn main() {
	if let Ok(code) = std::env::var("VELIX_TEST_EXIT") {
		std::process::exit(code.parse().unwrap());
	}

	let path = std::env::var("VELIX_TEST_PID").unwrap();
	let next = format!("{path}.next");
	let url = std::env::var("VELIX_DEV_URL").unwrap();

	std::fs::write(format!("{path}.url"), url).unwrap();
	std::fs::write(&next, std::process::id().to_string()).unwrap();
	std::fs::rename(next, path).unwrap();
	std::thread::sleep(std::time::Duration::from_secs(60));
}
"#;
/// 型検査の代わりに番号を残し、常に成功を返す。入力が閉じても自分からは終わらない。
const CHECKER: &str = r#"#!/bin/sh
echo $$ > "$VELIX_TEST_PID.checker.next"
mv "$VELIX_TEST_PID.checker.next" "$VELIX_TEST_PID.checker"
while read -r _; do
	echo '[]'
done
exec sleep 60
"#;
const HOST_PATH: &str = "source/crates/velix-shell-headless/src/main.rs";

/// 隔離したソース、キャッシュ、アプリ。
struct Workspace(tempfile::TempDir);

/// テストが途中で失敗しても残さないプロセス。
struct Running(Child);

impl Workspace {
	/// 依存のないホストと、最小のアプリを用意する。
	fn new() -> Self {
		let space = Self(tempfile::tempdir().unwrap());

		space.write(
			"source/Cargo.toml",
			"[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\"]\n",
		);

		for name in ["velix-engine", "velix-shell-headless"] {
			space.write(
				&format!("source/crates/{name}/Cargo.toml"),
				&format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"),
			);
		}

		space.write("source/crates/velix-engine/src/lib.rs", "");
		space.write(HOST_PATH, HOST);
		space.write("app/src/App.tsx", "export default () => <view />;\n");

		space
	}

	/// 一時ディレクトリの場所を返す。
	fn root(&self) -> &Path {
		self.0.path()
	}

	/// 親ディレクトリごとファイルを書く。
	fn write(&self, path: &str, body: &str) {
		let path = self.root().join(path);

		fs::create_dir_all(path.parent().unwrap()).unwrap();
		fs::write(path, body).unwrap();
	}

	/// 隔離した場所だけを使う velix コマンド。
	fn velix(&self, args: &[&str]) -> Command {
		let mut command = Command::new(env!("CARGO_BIN_EXE_velix"));

		command
			.env("VELIX_HOME", self.root().join("home"))
			.env("VELIX_SOURCE", self.root().join("source"))
			.env("VELIX_LANG", "ja")
			.args(args);

		command
	}

	/// ホストを準備する。
	fn setup(&self) -> Output {
		self.velix(&["setup", "headless"]).output().unwrap()
	}

	/// 準備済みのホストでアプリを起動するコマンド。
	fn dev(&self) -> Command {
		let mut command = self.velix(&["dev", "headless", "--frozen", "--root"]);

		command.arg(self.root().join("app"));

		command
	}
}

impl Running {
	/// 時間内に終了すれば終了コードを返す。シグナルで止まった場合と時間切れは失敗にする。
	fn exit_code(&mut self) -> i32 {
		let start = Instant::now();

		while start.elapsed() < Duration::from_secs(10) {
			if let Some(status) = self.0.try_wait().unwrap() {
				return status.code().expect("シグナルで終了しました");
			}

			std::thread::sleep(Duration::from_millis(20));
		}

		panic!("終了しません");
	}
}

impl Drop for Running {
	/// 終了済みなら何もしない。
	fn drop(&mut self) {
		let _ = self.0.kill();
		let _ = self.0.wait();
	}
}

/// 標準出力を文字列にする。
fn stdout(output: &Output) -> String {
	String::from_utf8_lossy(&output.stdout).into_owned()
}

/// ホストが残した番号を待つ。
fn wait_pid(path: &Path) -> String {
	let start = Instant::now();

	while start.elapsed() < Duration::from_secs(10) {
		if let Ok(pid) = fs::read_to_string(path) {
			return pid;
		}

		std::thread::sleep(Duration::from_millis(20));
	}

	panic!("ホストが起動しません");
}

/// ホストが残した接続先で、開発サーバーが待ち受けているかを返す。
fn listening(path: &Path) -> bool {
	let url = fs::read_to_string(path.with_extension("url")).unwrap();

	TcpStream::connect(url.strip_prefix("ws://").unwrap()).is_ok()
}

/// シグナルを送り、相手がいたかを返す。`0` は存在だけを調べる。
fn signal(name: &str, pid: &str) -> bool {
	Command::new("kill")
		.args(["-s", name, pid])
		.stderr(Stdio::null())
		.status()
		.unwrap()
		.success()
}

/// 失敗したビルドをキャッシュせず、ソースを直せば同じコマンドで準備できる。
#[test]
fn failed_host_build_recovers_after_the_source_is_fixed() {
	let space = Workspace::new();

	space.write(HOST_PATH, "fn main() { let }\n");

	for _ in 0..2 {
		assert!(!space.setup().status.success());
	}

	let frozen = space.dev().output().unwrap();

	assert!(!frozen.status.success());
	assert!(String::from_utf8_lossy(&frozen.stderr).contains("velix setup headless"));

	space.write(HOST_PATH, HOST);
	let fixed = space.setup();

	assert!(
		fixed.status.success(),
		"{}",
		String::from_utf8_lossy(&fixed.stderr)
	);
	assert!(stdout(&fixed).contains("保存しました"));

	// 後から壊しても、前の成果物は残り、元に戻せば作り直さずに使える。
	space.write(HOST_PATH, "fn main() { let }\n");
	assert!(!space.setup().status.success());
	space.write(HOST_PATH, HOST);
	assert!(stdout(&space.setup()).contains("準備済み"));
}

/// Ctrl+C で自分が起動したホストだけを止め、正常終了する。ホストの異常終了は失敗として返す。
#[test]
fn dev_stops_only_its_own_host_and_reports_failures() {
	let space = Workspace::new();

	let ready = space.setup();

	assert!(
		ready.status.success(),
		"{}",
		String::from_utf8_lossy(&ready.stderr)
	);

	let start = |name: &str| {
		let path = space.root().join(name);

		let dev = space
			.dev()
			.env("VELIX_TEST_PID", &path)
			.stderr(Stdio::null())
			.spawn()
			.unwrap();

		(Running(dev), wait_pid(&path))
	};
	let (mut first, first_host) = start("first");
	let (mut second, second_host) = start("second");

	assert!(signal("INT", &first.0.id().to_string()));
	assert_eq!(first.exit_code(), 0);
	assert!(!signal("0", &first_host), "ホストが残っています");
	assert!(signal("0", &second_host), "別の dev のホストを止めました");
	assert!(second.0.try_wait().unwrap().is_none());

	assert!(signal("TERM", &second.0.id().to_string()));
	assert_eq!(second.exit_code(), 0);
	assert!(!signal("0", &second_host), "ホストが残っています");

	let failed = space.dev().env("VELIX_TEST_EXIT", "3").output().unwrap();

	assert_eq!(failed.status.code(), Some(1));
	assert!(String::from_utf8_lossy(&failed.stderr).contains("異常終了"));
}

/// 終了のたびに型検査とホストのプロセス、開発用の接続を残さず、同じアプリを起動し直せる。
#[test]
fn dev_releases_children_and_connections_before_restarting() {
	let space = Workspace::new();
	let node = space.root().join("bin/node");
	let path = std::env::var("PATH").unwrap();
	let path = format!("{}:{path}", space.root().join("bin").display());

	space.write("bin/node", CHECKER);
	fs::set_permissions(node, fs::Permissions::from_mode(0o755)).unwrap();
	space.write("app/tsconfig.json", "{}\n");
	space.write("app/node_modules/typescript/bin/tsc", "");
	assert!(space.setup().status.success());

	for name in ["first", "again"] {
		let file = space.root().join(name);
		let mut dev = Running(
			space
				.dev()
				.env("PATH", &path)
				.env("VELIX_TEST_PID", &file)
				.stderr(Stdio::null())
				.spawn()
				.unwrap(),
		);
		let host = wait_pid(&file);
		let checker = wait_pid(&file.with_extension("checker"));
		let checker = checker.trim();

		assert!(signal("0", &host));
		assert!(signal("0", checker));
		assert!(listening(&file));

		assert!(signal("INT", &dev.0.id().to_string()));
		assert_eq!(dev.exit_code(), 0);
		assert!(!signal("0", &host), "ホストが残っています");
		assert!(!signal("0", checker), "型検査が残っています");
		assert!(!listening(&file), "開発用の接続が残っています");
	}
}
