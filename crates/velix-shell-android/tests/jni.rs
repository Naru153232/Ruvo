//! デスクトップの JVM から共有ライブラリを読み込み、JNI の境界を確認する。
//!
//! Java 側の確認は tests/java にある。JDK がなければ、そのことを表示して飛ばす。
//! Android の描画面と logcat は、この方法では確認できない。

#[cfg(feature = "development")]
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
#[cfg(feature = "development")]
use std::thread;

#[cfg(feature = "development")]
use tungstenite::Message;
use velix_protocol::{Asset, Module, Style};
#[cfg(feature = "development")]
use velix_protocol::{EngineMessage, ServerMessage};

/// 画面の上端に入力欄が1つ、その下に画像があるアプリ。
const APP: &str = "
const { commit, onEvent, hostInfo } = globalThis.__velix;
commit([['create',1,'view'],['create',2,'input'],['insert',1,2,null],
	['create',3,'image'],['prop',3,'src','velix-asset:src/logo.png'],['insert',1,3,null],
	['create',4,'button'],['text',5,'送信'],['insert',4,5,null],['insert',1,4,null],
	['create',10,'view'],['prop',10,'role','slider'],['prop',10,'aria-label','音量'],
	['prop',10,'aria-valuenow',5],['prop',10,'aria-valuemax',10],['insert',1,10,null],['root',1]]);
// カメラを組み込んだホストでは、受け取った結果をボタンの文字で示す。
let presses = 0;
if (hostInfo.camera) {
	commit([['create',6,'button'],['text',7,'撮影'],['insert',6,7,null],['insert',1,6,null]]);
	globalThis.__velix.deviceResult = m => {
		if (m.id === 8) commit([['setText',7,m.error || JSON.parse(m.value).src]]);
	};
}
// 位置を有効にした同梱版だけで許可照会と測位の結果を表示する。
let fixes = 0;
if (hostInfo.location) {
	commit([['create',8,'button'],['text',9,'座標'],['insert',8,9,null],['insert',1,8,null]]);
	const receive = globalThis.__velix.deviceResult;
	globalThis.__velix.deviceResult = m => {
		if (m.id === 11) commit([['setText',9,m.error || m.value]]);
		else if (m.id === 12) {
			const r = !m.error && JSON.parse(m.value);
			commit([['setText',9,m.error || [r.latitude,r.longitude,r.accuracy,r.timestamp].join('/')]]);
		} else if (receive) receive(m);
	};
}
// 起動時は拒否される。同じ要求を支援技術によるボタン操作から行う。
commit([['device',1,'copy','未操作'],['device',2,'impact','light']]);
let volume = 5;
onEvent((id, type, payload) => {
	if (id === 10 && type === 'keydown') {
		const step = { ArrowUp: 1, ArrowDown: -1 }[payload.key];

		if (step) {
			volume += step;
			commit([['prop',10,'aria-valuenow',volume]]);
			return true;
		}
	}
	if (id === 8 && type === 'click') {
		if (fixes++ === 0) commit([['location',11,'query'],['location',12,'current'],['location',12,'cancel']]);
		else commit([['location',12,'current']]);
	}
	if (id === 6 && type === 'click') {
		if (presses++ === 0) commit([['camera',7,'capture'],['camera',7,'cancel']]);
		else commit([['camera',8,'capture']]);
	}
	if (id === 4 && type === 'click') {
		if (hostInfo.clipboardWrite) commit([['device',3,'copy','日本語🌸']]);
		if (hostInfo.haptics) commit([['device',4,'impact','heavy']]);
		if (hostInfo.notifications) commit([['notification',5,'query'],['notification',5,'cancel'],
			['notification',6,'show','光🌸','本文']]);
	}
});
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

	if cfg!(feature = "development") && dir.join(&name).is_file() {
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

	if !cfg!(feature = "development") {
		let mut features = vec!["packaged"];

		if cfg!(feature = "storage") {
			features.push("storage");
		}

		if cfg!(feature = "files") {
			features.push("files");
		}

		if cfg!(feature = "haptics") {
			features.push("haptics");
		}

		if cfg!(feature = "notifications") {
			features.push("notifications");
		}

		if cfg!(feature = "location") {
			features.push("location");
		}

		if cfg!(feature = "camera") {
			features.push("camera");
		}

		cargo.args(["--no-default-features", "--features", &features.join(",")]);
	}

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

/// 開発接続と同梱ファイルでまったく同じアプリを試す。
fn application() -> velix_compiler::UpdateSet {
	velix_compiler::UpdateSet {
		entry: "src/App.tsx".into(),
		modules: vec![Module {
			id: "src/App.tsx".into(),
			code: APP.into(),
			map: None,
		}],
		styles: vec![Style {
			id: "src/App.css".into(),
			css: "input { height: 50px; width: 200px } image { width: 20px }".into(),
		}],
		assets: vec![Asset {
			id: "src/logo.png".into(),
			data: "画像".into(),
		}],
		..Default::default()
	}
}

/// 開発サーバーの代わりに1回だけ接続を受け、トークンを確かめて画面を送る。
#[cfg(feature = "development")]
fn serve(listener: &TcpListener) {
	let mut socket = tungstenite::accept(listener.accept().unwrap().0).unwrap();
	let hello = socket.read().unwrap().into_text().unwrap();
	let expected = EngineMessage::hello("secret", "android");

	assert_eq!(EngineMessage::from_json(&hello).unwrap(), expected);
	let update = ServerMessage::Update(application().into_update(1));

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

	let mut java = Command::new(java_tool("java"));
	let mut library = std::ffi::OsString::from("-Djava.library.path=");

	library.push(library_folder());
	java.args(["-Xcheck:jni", "-Dstderr.encoding=UTF-8"])
		.arg(format!("-Dvelix.haptics={}", cfg!(feature = "haptics")))
		.arg(format!(
			"-Dvelix.notifications={}",
			cfg!(feature = "notifications")
		))
		.arg(format!("-Dvelix.location={}", cfg!(feature = "location")))
		.arg(format!("-Dvelix.camera={}", cfg!(feature = "camera")))
		.arg(library)
		.arg("-cp")
		.arg(classes.path())
		.arg("dev.velix.shell.JniTest");
	#[cfg(feature = "development")]
	{
		let listener = TcpListener::bind("127.0.0.1:0").unwrap();
		let url = format!("ws://{}", listener.local_addr().unwrap());
		let config = serde_json::json!({ "url": url, "token": "secret" }).to_string();
		let server = thread::spawn(move || serve(&listener));

		run(java.arg(config));
		server.join().unwrap();
	}
	#[cfg(not(feature = "development"))]
	{
		let files = application();
		let script = classes.path().join("application.js");
		let resources = classes.path().join("resources.json");

		std::fs::write(&script, files.bundle().unwrap()).unwrap();
		std::fs::write(
			&resources,
			serde_json::to_vec(&velix_protocol::Resources {
				styles: files.styles,
				assets: files.assets,
			})
			.unwrap(),
		)
		.unwrap();
		run(java.arg(script).arg(resources));
	}
}
