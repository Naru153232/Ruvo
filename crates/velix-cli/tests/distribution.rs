//! `velix build web` の実際の成果物に開発用の情報が入らないことと、失敗後のやり直しを検査する。
//!
//! 実際の wasm をビルドするため標準では保留する。次のコマンドで実行する。
//! `cargo test -p velix-cli --test distribution -- --ignored`
//! 混入が残っている項目は `--ignored` でも失敗する。担当の修正で成功に変わる。

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Web の配布先に置かれるファイル。増減するときは混入がないかを確認して更新する。
const FILES: [&str; 20] = [
	"accessibility.js",
	"application.js",
	"canvas-renderer.js",
	"diagnostics.js",
	"fonts.js",
	"host.css",
	"images.js",
	"index.html",
	"keyboard-input.js",
	"lifecycle.js",
	"main.js",
	"pointer-input.js",
	"resources.json",
	"script-host.js",
	"surface.js",
	"text-input.js",
	"velix-shell-web.wasm",
	"viewport.js",
	"wasm-host.js",
	"wasm-memory.js",
];

const APP: &str = r#"import { View, Text, Button, state } from "velix";
import { label } from "sample";
import "./App.css";

export default function App(): import("velix/jsx-runtime").JSX.Element {
	const tally = state(0);

	return (
		<View className="screen">
			<Text>{`${label} ${tally.value}`}</Text>
			<Button onPress={() => tally.value++}>増やす</Button>
		</View>
	);
}
"#;

/// 一時ディレクトリのアプリと、ビルドに使う保存先。
struct Sandbox {
	dir: tempfile::TempDir,
}

impl Sandbox {
	/// 雛形に、node_modules のパッケージとソースマップ指定を加えたアプリを作る。
	fn new() -> Self {
		let sandbox = Self {
			dir: tempfile::tempdir().unwrap(),
		};

		let app = sandbox.app();
		success(&sandbox.velix(&["create", app.to_str().unwrap()]));
		sandbox.write("src/App.tsx", APP);
		sandbox.write("src/App.css", ".screen { gap: 4px; }\n");
		sandbox.write(
			"node_modules/sample/package.json",
			r#"{"name":"sample","type":"module","main":"index.js","types":"index.d.ts"}"#,
		);
		sandbox.write(
			"node_modules/sample/index.js",
			"export const label = \"回数\";\n//# sourceMappingURL=index.js.map\n",
		);
		sandbox.write(
			"node_modules/sample/index.d.ts",
			"export declare const label: string;\n",
		);

		sandbox
	}

	/// アプリのルート。
	fn app(&self) -> PathBuf {
		self.dir.path().join("app")
	}

	/// アプリ内にファイルを書く。
	fn write(&self, path: &str, body: &str) {
		let path = self.app().join(path);

		fs::create_dir_all(path.parent().unwrap()).unwrap();
		fs::write(path, body).unwrap();
	}

	/// このリポジトリをソースとし、保存先を隔離した CLI を実行する。
	fn velix(&self, args: &[&str]) -> Output {
		Command::new(env!("CARGO_BIN_EXE_velix"))
			.args(args)
			.env("VELIX_SOURCE", source())
			.env("VELIX_HOME", self.dir.path().join("home"))
			.output()
			.unwrap()
	}

	/// Web の配布ビルドを実行する。
	fn build(&self) -> Output {
		let app = self.app();

		self.velix(&["build", "web", "--root", app.to_str().unwrap()])
	}

	/// 配布先の全ファイルを名前ごとに読む。サブディレクトリがあれば失敗する。
	fn package(&self) -> BTreeMap<String, Vec<u8>> {
		let mut files = BTreeMap::new();

		for entry in fs::read_dir(self.app().join("dist/web")).unwrap() {
			let entry = entry.unwrap();
			let name = entry.file_name().into_string().unwrap();

			assert!(entry.file_type().unwrap().is_file(), "{name}");
			files.insert(name, fs::read(entry.path()).unwrap());
		}

		files
	}
}

/// このリポジトリのルート。
fn source() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../..")
		.canonicalize()
		.unwrap()
}

/// コマンドの出力をまとめて読む。
fn log(output: &Output) -> String {
	format!(
		"{}{}",
		String::from_utf8_lossy(&output.stdout),
		String::from_utf8_lossy(&output.stderr)
	)
}

/// 失敗したコマンドは出力を示して止める。
fn success(output: &Output) {
	assert!(output.status.success(), "{}", log(output));
}

/// バイナリも含めて、指定の文字列があるかを調べる。
fn contains(bytes: &[u8], text: &str) -> bool {
	bytes
		.windows(text.len())
		.any(|part| part == text.as_bytes())
}

/// どの配布ファイルにも指定の文字列がないことを確かめる。
fn assert_absent(files: &BTreeMap<String, Vec<u8>>, texts: &[&str]) {
	for (name, bytes) in files {
		for text in texts {
			assert!(!contains(bytes, text), "{name} に {text} が残っています");
		}
	}
}

/// 開発接続、ホットリロード、トークン、アプリとソースの場所、ソースマップが入らない。
#[test]
#[ignore = "実際の wasm をビルドする"]
fn web_package_has_no_development_data() {
	let sandbox = Sandbox::new();
	success(&sandbox.build());
	let files = sandbox.package();

	assert_eq!(files.keys().collect::<Vec<_>>(), FILES);

	let temporary = sandbox.dir.path().canonicalize().unwrap();
	let source = source();
	assert_absent(
		&files,
		&[
			"__velix/dev.json",
			"X-Velix-Dev",
			"VELIX_TOKEN",
			"storageScope\":",
			"moduleScopes",
			"developmentModules",
			"collectStale",
			"sourceMappingURL",
			"sourcesContent",
			temporary.to_str().unwrap(),
			source.to_str().unwrap(),
		],
	);
	for (name, bytes) in &files {
		if name.ends_with(".js") {
			assert!(!contains(bytes, "WebSocket"), "{name}");
			assert!(!contains(bytes, "ws://"), "{name}");
		}
	}
}

/// 依存クレートの場所から、ビルドした人のホームディレクトリが分からない。
#[test]
#[ignore = "CLI の修正待ち。wasm に Cargo の依存ソースの絶対パスが残る"]
fn web_package_has_no_cargo_paths() {
	let sandbox = Sandbox::new();
	success(&sandbox.build());

	let cargo = std::env::var("CARGO_HOME")
		.unwrap_or_else(|_| format!("{}/.cargo", std::env::var("HOME").unwrap()));
	assert_absent(&sandbox.package(), &[&cargo]);
}

/// ホットリロードで状態を引き継ぐためのキーは、配布用の JS に不要。
#[test]
#[ignore = "コンパイラの修正待ち。$$velix と状態のキーが残る"]
fn web_package_has_no_hot_reload_keys() {
	let sandbox = Sandbox::new();
	success(&sandbox.build());
	let files = sandbox.package();
	let application = &files["application.js"];

	for key in ["src/App.tsx#App", "`tally`"] {
		assert!(!contains(application, key), "{key} が残っています");
	}
}

/// 型や構文の誤りでは前の成果物を残し、直せば同じ場所へビルドし直せる。
#[test]
#[ignore = "実際の wasm をビルドする"]
fn failed_build_keeps_the_previous_package_and_can_be_retried() {
	let sandbox = Sandbox::new();
	success(&sandbox.build());
	let first = sandbox.package();

	let broken = [
		APP.replace("state(0)", "state<string>(0)"),
		APP.replace("</View>", ""),
	];
	for text in broken {
		sandbox.write("src/App.tsx", &text);
		let output = sandbox.build();

		assert!(!output.status.success());
		assert!(log(&output).contains("App.tsx"), "{}", log(&output));
		assert!(sandbox.package() == first, "前の成果物が変わりました");
	}

	sandbox.write("src/App.tsx", &APP.replace("増やす", "加える"));
	success(&sandbox.build());

	let next = sandbox.package();
	assert!(contains(&next["application.js"], "加える"));
	assert!(!contains(&next["application.js"], "増やす"));

	// 途中で使った一時ディレクトリは残らない。
	for entry in fs::read_dir(sandbox.app().join("dist")).unwrap() {
		let entry = entry.unwrap();
		let temporary = entry.file_type().unwrap().is_dir() && entry.file_name() != "web";

		assert!(!temporary, "{:?}", entry.file_name());
	}
}
