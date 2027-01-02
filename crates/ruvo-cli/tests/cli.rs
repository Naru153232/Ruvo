//! `ruvo setup` と `ruvo dev` を実際に動かす。エンジンは代役。
#![cfg(unix)]

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// 親ディレクトリごとファイルを書く。
fn write(root: &Path, path: &str, body: &str) {
	let path = root.join(path);

	fs::create_dir_all(path.parent().unwrap()).unwrap();
	fs::write(path, body).unwrap();
}

/// 依存のない小さなワークスペース。shell は代役の実行ファイルに置き換わるだけ。
fn fake_source(dir: &Path) {
	write(
		dir,
		"Cargo.toml",
		"[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\"]\n",
	);

	for name in ["ruvo-engine", "ruvo-shell-headless"] {
		write(
			dir,
			&format!("crates/{name}/Cargo.toml"),
			&format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"),
		);
	}

	write(dir, "crates/ruvo-engine/src/lib.rs", "");
	write(
		dir,
		"crates/ruvo-shell-headless/src/main.rs",
		r#"// テスト用ホストへ処理を引き継ぐ。
use std::os::unix::process::CommandExt;
/// プロセスをテストの実行ファイルで置き換える。
fn main() {
	let error = std::process::Command::new(std::env::var("RUVO_FAKE_SHELL").unwrap()).exec();
	panic!("{error}");
}
"#,
	);
}

/// 隔離した RUVO_HOME を使う ruvo コマンド。
fn ruvo(source: &Path, home: &Path) -> Command {
	let mut command = Command::new(env!("CARGO_BIN_EXE_ruvo"));

	command.env("RUVO_HOME", home).env("RUVO_SOURCE", source);
	command.env("RUVO_LANG", "ja");
	command
}

/// 代役の Engine の実行ファイル。
fn fake_shell() -> PathBuf {
	let bin = Path::new(env!("CARGO_BIN_EXE_ruvo"));

	bin.parent().unwrap().join("examples/fake_shell")
}

/// テストが失敗しても dev を残さない。
struct Kill(Child);
impl Drop for Kill {
	/// dev を止める。
	fn drop(&mut self) {
		// SIGTERM なら ruvo がアプリも終了させる。
		let _ = Command::new("kill").arg(self.0.id().to_string()).status();
		let _ = self.0.wait();
	}
}

/// 条件に合う行がログに出るまで待つ。
fn wait_line(log: &Path, what: impl Fn(&str) -> bool) -> String {
	let start = Instant::now();

	while start.elapsed() < Duration::from_secs(10) {
		let text = fs::read_to_string(log).unwrap_or_default();
		// 書き込み途中の行は見ない。
		let complete = &text[..text.rfind('\n').map_or(0, |i| i + 1)];

		if let Some(line) = complete.lines().find(|l| what(l)) {
			return line.to_string();
		}

		std::thread::sleep(Duration::from_millis(20));
	}

	panic!(
		"届きません: {}",
		fs::read_to_string(log).unwrap_or_default()
	);
}

/// 準備から差分の送信まで。
#[test]
fn setup_then_dev_sends_only_changes_without_cargo() {
	let dir = tempfile::tempdir().unwrap();
	let (source, home, app) = (
		dir.path().join("source"),
		dir.path().join("home"),
		dir.path().join("app"),
	);

	fake_source(&source);
	write(
		&app,
		"src/App.tsx",
		"import \"./app.css\";\nexport default () => <view />;\n",
	);
	write(&app, "src/app.css", "view { width: 1px }");

	let early = ruvo(&source, &home)
		.args(["dev", "headless", "--frozen", "--root"])
		.arg(&app)
		.output()
		.unwrap();

	assert!(!early.status.success());
	assert!(String::from_utf8_lossy(&early.stderr).contains("ruvo setup headless"));

	let setup = || {
		ruvo(&source, &home)
			.args(["setup", "headless"])
			.output()
			.unwrap()
	};
	let first = setup();

	assert!(
		first.status.success(),
		"{}",
		String::from_utf8_lossy(&first.stderr)
	);
	assert!(String::from_utf8_lossy(&first.stdout).contains("保存しました"));
	assert!(String::from_utf8_lossy(&setup().stdout).contains("準備済み"));

	// dev 中に cargo が呼ばれたら分かるようにする。
	let marker = dir.path().join("cargo-was-called");
	let shim = dir.path().join("shim/cargo");

	write(
		dir.path(),
		"shim/cargo",
		&format!("#!/bin/sh\ntouch {}\nexit 1\n", marker.display()),
	);
	fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();
	let path = format!(
		"{}:{}",
		shim.parent().unwrap().display(),
		std::env::var("PATH").unwrap()
	);

	let log = dir.path().join("log");
	let _dev = Kill(
		ruvo(&source, &home)
			.args(["dev", "headless", "--root"])
			.arg(&app)
			.env("PATH", path)
			.env("RUVO_FAKE_SHELL", fake_shell())
			.env("RUVO_FAKE_LOG", &log)
			.stderr(Stdio::null())
			.spawn()
			.unwrap(),
	);
	let full = wait_line(&log, |l| l.contains("\"rev\":1"));

	assert!(
		full.contains("src/App.tsx") && full.contains("src/app.css"),
		"{full}"
	);
	assert!(wait_line(&log, |l| l.starts_with("second ")).contains("src/App.tsx"));
	assert_eq!(
		wait_line(&log, |l| l.starts_with("rejected")),
		"rejected true"
	);

	// 起動後はホストが使用中。照合は同時に実行でき、削除だけは開始できない。
	let check = ruvo(&source, &home)
		.args(["cache", "--verify"])
		.output()
		.unwrap();

	assert!(check.status.success());
	let busy = ruvo(&source, &home)
		.args(["cache", "--prune", "--apply"])
		.output()
		.unwrap();

	assert!(!busy.status.success());
	assert!(String::from_utf8_lossy(&busy.stderr).contains("使用中"));

	let saved = Instant::now();

	write(&app, "src/app.css", "view { width: 2px }");
	let delta = wait_line(&log, |l| l.starts_with('{') && l.contains("\"rev\":2"));

	println!("保存から受信まで {:?}", saved.elapsed());
	assert!(
		delta.contains("width: 2px") && delta.contains("\"modules\":[]"),
		"{delta}"
	);

	// 壊れた保存は送らず、直した保存で、CSS の import を消した分も含めて届く。
	write(&app, "src/App.tsx", "export default (");
	let diagnostic = wait_line(&log, |l| l.contains("\"type\":\"diagnostic\""));

	assert!(diagnostic.contains("src/App.tsx"));
	assert!(!fs::read_to_string(&log).unwrap().contains("\"rev\":3"));
	write(&app, "src/App.tsx", "export default () => <text />;\n");
	let fixed = wait_line(&log, |l| l.starts_with('{') && l.contains("\"rev\":3"));

	assert!(fixed.contains("\"removed\":[\"src/app.css\"]"), "{fixed}");
	assert!(
		fs::read_to_string(&log)
			.unwrap()
			.contains("\"message\":null")
	);
	assert!(!marker.exists(), "dev が cargo を呼びました");
}

/// 監視を止めた場合も初回は描画に必要な全件を送り、保存しても再送しない。
#[test]
fn hot_reload_disabled_keeps_the_initial_revision() {
	let dir = tempfile::tempdir().unwrap();
	let source = dir.path().join("source");
	let home = dir.path().join("home");
	let app = dir.path().join("app");
	let log = dir.path().join("log");

	fake_source(&source);
	write(
		&app,
		"ruvo.config.ts",
		"export default { development: { hotReload: false } };",
	);
	write(
		&app,
		"src/App.tsx",
		"export default () => <text>保存前</text>;",
	);
	let mut dev = Kill(
		ruvo(&source, &home)
			.args(["dev", "headless", "--root"])
			.arg(&app)
			.env("RUVO_FAKE_SHELL", fake_shell())
			.env("RUVO_FAKE_LOG", &log)
			.spawn()
			.unwrap(),
	);
	let first = wait_line(&log, |line| line.starts_with("second "));

	assert!(first.contains("\"rev\":1") && first.contains("src/App.tsx"));
	write(
		&app,
		"src/App.tsx",
		"export default () => <text>保存後</text>;",
	);
	// 通常の集約上限を越えても接続が生きており、更新番号が進まないことを確かめる。
	std::thread::sleep(Duration::from_millis(650));
	assert!(dev.0.try_wait().unwrap().is_none());
	let messages = fs::read_to_string(&log).unwrap();

	assert!(!messages.contains("\"rev\":2"), "{messages}");
}

/// 未対応のプラットフォームはそう表示する。
#[test]
fn unsupported_platforms_say_so() {
	let dir = tempfile::tempdir().unwrap();

	fake_source(dir.path());

	let out = ruvo(dir.path(), dir.path())
		.args(["dev", "windows"])
		.output()
		.unwrap();

	assert!(!out.status.success());
	assert!(String::from_utf8_lossy(&out.stderr).contains("Windows 上でのみ"));
}

/// web は wasm と静的ファイルをキャッシュして配信し、接続には全件を送る。
#[test]
fn web_serves_cached_files_and_accepts_the_token() {
	let dir = tempfile::tempdir().unwrap();
	let (source, home, app) = (
		dir.path().join("source"),
		dir.path().join("home"),
		dir.path().join("app"),
	);

	fake_source(&source);
	write(
		&source,
		"crates/ruvo-shell-web/Cargo.toml",
		"[package]\nname = \"ruvo-shell-web\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
	);
	write(&source, "crates/ruvo-shell-web/src/main.rs", "fn main() {}");
	write(
		&source,
		"crates/ruvo-shell-web/web/index.html",
		"<p>ruvo</p>",
	);
	write(&app, "src/App.tsx", "export default () => <view />;\n");

	// setup を呼ばず、初回の dev だけで Web の成果物が準備される。
	let mut child = ruvo(&source, &home)
		.args(["dev", "web", "--no-open", "--root"])
		.arg(&app)
		.stderr(Stdio::piped())
		.spawn()
		.unwrap();
	let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
	let _dev = Kill(child);
	let page = lines
		.find_map(|l| {
			l.unwrap()
				.split_once("http://")
				.map(|(_, url)| url.to_string())
		})
		.unwrap();

	assert!(!page.contains("token") && !page.contains('#'));
	let address = page.strip_suffix('/').unwrap();
	let path = "/__ruvo/dev.json";

	assert!(get(address, address, path).starts_with("HTTP/1.1 404"));

	for extra in [
		"Origin: https://other.example",
		"Sec-Fetch-Site: cross-site",
	] {
		let headers = format!("X-Ruvo-Dev: 1\r\n{extra}\r\n");

		assert!(get_with_headers(address, address, path, &headers).starts_with("HTTP/1.1 404"));
	}

	let settings = get_with_headers(
		address,
		address,
		path,
		"X-Ruvo-Dev: 1\r\nSec-Fetch-Site: same-origin\r\n",
	);

	assert!(settings.contains("Cache-Control: no-store"));
	assert!(settings.contains("Cross-Origin-Resource-Policy: same-origin"));
	let (_, body) = settings.split_once("\r\n\r\n").unwrap();
	let config: serde_json::Value = serde_json::from_str(body).unwrap();
	let scope = config["storageScope"].as_str().unwrap();

	assert!(scope.len() == 64 && scope.bytes().all(|byte| byte.is_ascii_hexdigit()));
	let token = config["token"].as_str().unwrap();
	let url = config["url"].as_str().unwrap();

	assert!(!page.contains(token));
	assert!(get(address, address, "/").ends_with("<p>ruvo</p>"));
	assert!(get(address, address, "/ruvo-shell-web.wasm").contains("application/wasm"));
	assert!(get(address, address, "/../manifest.json").starts_with("HTTP/1.1 404"));
	assert!(get(address, "evil.example", "/").starts_with("HTTP/1.1 404"));

	let (mut socket, _) = tungstenite::connect(url).unwrap();
	let hello = ruvo_protocol::EngineMessage::hello(token, "web").to_json();

	socket.send(hello.into()).unwrap();
	let full = socket.read().unwrap().into_text().unwrap();

	assert!(full.contains("src/App.tsx"), "{full}");
}

/// Host ヘッダーを指定して GET する。
fn get(address: &str, host: &str, path: &str) -> String {
	get_with_headers(address, host, path, "")
}

/// 開発専用の設定取得と、通常の GET の違いを検証する。
fn get_with_headers(address: &str, host: &str, path: &str, headers: &str) -> String {
	let mut stream = TcpStream::connect(address).unwrap();

	write!(
		stream,
		"GET {path} HTTP/1.1\r\nHost: {host}\r\n{headers}\r\n"
	)
	.unwrap();
	let mut response = Vec::new();

	stream.read_to_end(&mut response).unwrap();
	String::from_utf8_lossy(&response).into_owned()
}

/// ほかの OS の対象は、型検査や Rust の準備を始める前に断る。ほかの対象と並べても同じ。
#[test]
fn unsupported_host_is_reported_before_any_work() {
	let temporary = tempfile::tempdir().unwrap();
	let root = temporary.path();
	let app = root.join("app");

	// 先に型検査へ進むと、この壊れたソースのエラーに変わる。
	write(&app, "src/App.tsx", "export default 1 +;");

	for arguments in [
		&["build", "windows", "--root", app.to_str().unwrap()][..],
		&["dev", "web", "windows", "--root", app.to_str().unwrap()],
		&["setup", "web", "windows"],
	] {
		let output = ruvo(&root.join("missing"), &root.join("home"))
			.args(arguments)
			.output()
			.unwrap();
		let error = String::from_utf8_lossy(&output.stderr);

		assert_eq!(output.status.code(), Some(1), "{arguments:?}: {error}");
		assert_eq!(
			error.trim(),
			format!(
				"ruvo {} を使用しています\nエラー: windows は Windows 上でのみ実行できます",
				env!("RUVO_VERSION_TEXT")
			),
			"{arguments:?}"
		);
	}
}
