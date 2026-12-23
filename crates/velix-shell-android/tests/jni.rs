//! デスクトップの JVM から共有ライブラリを読み込み、JNI の境界を確認する。
//!
//! Java 側の確認は tests/java にある。JDK がなければ、そのことを表示して飛ばす。
//! Android の描画面と logcat は、この方法では確認できない。

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;

use tungstenite::Message;
use velix_protocol::{Asset, EngineMessage, Module, ServerMessage, Style, Update};

/// 画面の上端に入力欄が1つ、その下に画像があるアプリ。
const APP: &str = "
const { commit } = globalThis.__velix;
commit([['create',1,'view'],['create',2,'input'],['insert',1,2,null],
	['create',3,'image'],['prop',3,'src','velix-asset:src/logo.png'],['insert',1,3,null],['root',1]]);
";

/// JDK のコマンドの場所を返す。`JAVA_HOME` がなければ `PATH` から探す。
fn java_tool(name: &str) -> PathBuf {
	std::env::var_os("JAVA_HOME").map_or_else(
		|| PathBuf::from(name),
		|home| Path::new(&home).join("bin").join(name),
	)
}

/// テスト実行ファイルと cdylib が別ディレクトリになる Cargo にも対応する。
/// 作成日時で選ぶと別のビルドの JNI を読み込むため、Cargo が返す成果物名を使う。
fn library_folder() -> PathBuf {
	let executable = std::env::current_exe().unwrap();
	let dir = executable.parent().unwrap();
	let name = format!(
		"{}velix_shell_android{}",
		std::env::consts::DLL_PREFIX,
		std::env::consts::DLL_SUFFIX
	);
	if dir.join(&name).is_file() {
		return dir.to_owned();
	}
	let mut cargo = Command::new(env!("CARGO"));
	cargo.current_dir(env!("CARGO_MANIFEST_DIR")).args([
		"build",
		"--locked",
		"--lib",
		"-p",
		"velix-shell-android",
		"--message-format=json",
	]);
	if !cfg!(debug_assertions) {
		cargo.arg("--release");
	}
	let result = cargo.output().expect("JNI のビルドを開始できません");
	assert!(
		result.status.success(),
		"{}",
		String::from_utf8_lossy(&result.stderr)
	);
	for line in result.stdout.split(|b| *b == b'\n') {
		let Ok(message) = serde_json::from_slice::<serde_json::Value>(line) else {
			continue;
		};
		if message["reason"] != "compiler-artifact"
			|| message["target"]["name"] != "velix_shell_android"
		{
			continue;
		}
		for file in message["filenames"]
			.as_array()
			.into_iter()
			.flatten()
			.filter_map(|p| p.as_str())
		{
			let path = Path::new(file);
			if path.file_name() == Some(name.as_ref()) && path.is_file() {
				return path.parent().unwrap().to_path_buf();
			}
		}
	}
	panic!("Cargo の出力に {name} がありません")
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

/// 開発サーバーの代わりに1回だけ接続を受け、トークンを確かめて画面を送る。
fn serve(listener: &TcpListener) {
	let mut socket = tungstenite::accept(listener.accept().unwrap().0).unwrap();
	let hello = socket.read().unwrap().into_text().unwrap();
	let expected = EngineMessage::hello("secret", "android");
	assert_eq!(EngineMessage::from_json(&hello).unwrap(), expected);
	let update = ServerMessage::Update(Update {
		rev: 1,
		entry: "src/App.tsx".into(),
		modules: vec![Module {
			id: "src/App.tsx".into(),
			code: APP.into(),
			map: None,
		}],
		styles: vec![Style {
			id: "src/App.css".into(),
			css: "input { height: 50px; width: 200px }".into(),
		}],
		assets: vec![Asset {
			id: "src/logo.png".into(),
			data: "画像".into(),
		}],
		..Update::default()
	});
	socket.send(Message::text(update.to_json())).unwrap();
	// アプリが終わって切れるまで待つ。
	while socket.read().is_ok() {}
}

/// 接続、入力、クリップボード、誤った呼び出しを、Java から通しで確かめる。
#[test]
fn java_drives_the_host() {
	let javac = java_tool("javac");
	let found = Command::new(&javac)
		.arg("-version")
		.stdout(Stdio::null())
		.stderr(Stdio::null())
		.status();
	if found.is_err() {
		eprintln!("JDK がないので、JNI の確認を飛ばします");
		return;
	}
	let shell = Path::new(env!("CARGO_MANIFEST_DIR"));
	let classes = tempfile::tempdir().unwrap();
	run(Command::new(javac)
		.args(["-encoding", "UTF-8", "-d"])
		.arg(classes.path())
		.arg(shell.join("java/dev/velix/shell/HostCallbacks.java"))
		.arg(shell.join("java/dev/velix/shell/Native.java"))
		.arg(shell.join("tests/java/dev/velix/shell/JniTest.java")));

	let listener = TcpListener::bind("127.0.0.1:0").unwrap();
	let url = format!("ws://{}", listener.local_addr().unwrap());
	let config = serde_json::json!({ "url": url, "token": "secret" }).to_string();
	let server = thread::spawn(move || serve(&listener));
	let mut library = std::ffi::OsString::from("-Djava.library.path=");
	library.push(library_folder());
	run(Command::new(java_tool("java"))
		.args(["-Xcheck:jni", "-Dstderr.encoding=UTF-8"])
		.arg(library)
		.arg("-cp")
		.arg(classes.path())
		.args(["dev.velix.shell.JniTest", &config]));
	server.join().unwrap();
}
