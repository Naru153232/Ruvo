//! `ruvo build web` の実際の成果物に開発用の情報が入らないことと、失敗後のやり直しを検査する。
//!
//! 実際の wasm をビルドするため標準では保留する。次のコマンドで実行する。
//! `cargo test -p ruvo-cli --test distribution -- --ignored --test-threads=1`

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Web の配布先に置かれるファイル。増減するときは混入がないかを確認して更新する。
const FILES: &[&str] = &[
	"application.js",
	"diagnostics.js",
	"engine.js",
	"entry-path.js",
	"features.js",
	"host.css",
	"index.html",
	"main.js",
	"resources.json",
	"ruvo-shell-web.wasm",
	"surface.js",
];

/// 圧縮しない場合だけ、描画と入力の部品が個別に残る。
const SEPARATE: &[&str] = &[
	"accessibility.js",
	"canvas-filters.js",
	"canvas-renderer.js",
	"device.js",
	"elements.js",
	"fonts.js",
	"images.js",
	"keyboard-input.js",
	"lifecycle.js",
	"native-scroll.js",
	"pointer-input.js",
	"projector.js",
	"script-host.js",
	"selection-handles.js",
	"text-input.js",
	"viewport.js",
	"wasm-host.js",
	"wasm-memory.js",
];

const APP: &str = r#"import { View, Text, Button, state, type JSXElement } from "ruvo";
import { label } from "sample";
import "./App.css";

export default function App(): JSXElement {
	const tally = state(0);

	return (
		<View className="screen">
			<Text>{`${label} ${tally.value}`}</Text>
			<Button onPress={() => tally.value++}>増やす</Button>
		</View>
	);
}
"#;

/// テスト用の保存先。アプリと配布物は個別に作り、同じエンジンの再ビルドだけを省く。
/// ソースと機能構成の照合、同時ビルドの排他は CLI の通常の処理を通す。
fn test_home() -> PathBuf {
	Path::new(env!("CARGO_TARGET_TMPDIR")).join("distribution")
}

/// テストごとに独立したアプリ。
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

		success(&sandbox.ruvo(&["init", app.to_str().unwrap()]));
		sandbox.write("src/App.tsx", APP);
		sandbox.write("src/App.css", ".screen { gap: 4px; }\n");

		// インストールを省くため、ruvo/clock の条件付き exports も含めて手元の SDK を使う。
		sandbox.write(
			"node_modules/ruvo/package.json",
			&fs::read_to_string(source().join("packages/ruvo/package.json")).unwrap(),
		);
		let sources = source().join("packages/ruvo/src");
		let mut folders = vec![sources.clone()];

		while let Some(folder) = folders.pop() {
			for entry in fs::read_dir(folder).unwrap() {
				let path = entry.unwrap().path();

				if path.is_dir() {
					folders.push(path);
					continue;
				}

				let name = path.strip_prefix(&sources).unwrap().to_str().unwrap();
				let text = fs::read_to_string(&path).unwrap();

				sandbox.write(&format!("node_modules/ruvo/src/{name}"), &text);
			}
		}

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
	fn ruvo(&self, args: &[&str]) -> Output {
		Command::new(env!("CARGO_BIN_EXE_ruvo"))
			.args(args)
			.env("RUVO_SOURCE", source())
			.env("RUVO_LANG", "ja")
			.env("RUVO_NO_INSTALL", "1")
			.env("RUVO_HOME", test_home())
			.output()
			.unwrap()
	}

	/// Web の配布ビルドを実行する。
	fn build(&self) -> Output {
		let app = self.app();

		self.ruvo(&["build", "web", "--root", app.to_str().unwrap()])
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
fn assert_absent(files: &BTreeMap<String, Vec<u8>>, texts: &[String]) {
	for (name, bytes) in files {
		for text in texts {
			assert!(!contains(bytes, text), "{name} に {text} が残っています");
		}
	}
}

/// wasm のビルドを省く標準検査でも、配布一覧の重複は見つける。
#[test]
fn distribution_files_are_unique() {
	let all: BTreeSet<_> = FILES.iter().chain(SEPARATE).collect();

	assert_eq!(all.len(), FILES.len() + SEPARATE.len());
}

/// 開発接続、ホットリロード、トークン、アプリとソースの場所、ソースマップがないことを確かめる。
fn assert_clean(sandbox: &Sandbox, separate: &[&str]) {
	let files = sandbox.package();
	let expected: BTreeSet<_> = FILES.iter().chain(separate).copied().collect();
	let actual: BTreeSet<_> = files.keys().map(String::as_str).collect();

	assert_eq!(actual, expected);

	let mut forbidden = vec![
		"__ruvo/dev.json".to_string(),
		"X-Ruvo-Dev".to_string(),
		"settings.token".to_string(),
		"loadSettings".to_string(),
		"createEvaluator".to_string(),
		"./connection.js".to_string(),
		"moduleScopes".to_string(),
		"developmentModules".to_string(),
		"collectStale".to_string(),
		"WebSocket".to_string(),
		"sourcesContent".to_string(),
	];

	// macOS の一時ディレクトリのように、実体と表記が違う場所は両方を探す。
	for path in [sandbox.dir.path().to_path_buf(), source(), test_home()] {
		forbidden.push(path.to_str().unwrap().to_string());
		forbidden.push(path.canonicalize().unwrap().to_str().unwrap().to_string());
	}

	assert_absent(&files, &forbidden);

	for (name, bytes) in &files {
		// wasm は CSS の解析で、token という語と、コメントの sourceMappingURL を読む処理を正当に含む。
		// ws:// は、全部の構成が共有するメッセージの表に、書き方の説明としてだけ現れる。
		if !name.ends_with(".wasm") {
			assert!(!contains(bytes, "sourceMappingURL"), "{name}");
			assert!(!contains(bytes, "ws://"), "{name}");
		}

		// SDK は画面の計測の番号を token と呼ぶ。開発用の接続の token は上の一覧で調べている。
		if name.ends_with(".js") && name != "application.js" {
			assert!(!contains(bytes, "token"), "{name}");
		}
	}
}

/// 標準の設定で作った配布物に開発用の情報がない。
#[test]
#[ignore = "実際の wasm をビルドする"]
fn web_package_has_no_development_data() {
	let sandbox = Sandbox::new();

	success(&sandbox.build());

	assert_clean(&sandbox, &[]);

	// ホストの JS と CSS のコメントは、動作に要らないので配らない。
	for (name, bytes) in sandbox.package() {
		if name.ends_with(".js") || name.ends_with(".css") {
			assert!(!contains(&bytes, "/**"), "{name}");
		}
	}
}

/// 対応表と照合用の一覧は配布先の外に作り、配布物そのものは変えない。
#[test]
#[ignore = "実際の wasm をビルドする"]
fn symbols_are_kept_apart_from_the_package() {
	let sandbox = Sandbox::new();
	let app = sandbox.app();

	success(&sandbox.build());

	let plain = sandbox.package();
	let args = ["build", "web", "--root", app.to_str().unwrap(), "--symbols"];

	success(&sandbox.ruvo(&[&args[..], &["dist/web-symbols"]].concat()));
	assert!(
		sandbox.package() == plain,
		"対応表の有無で配布物が変わりました"
	);
	assert_clean(&sandbox, &[]);

	let map = fs::read_to_string(app.join("dist/web-symbols/application.js.map")).unwrap();
	let build = fs::read_to_string(app.join("dist/web-symbols/build.json")).unwrap();

	assert!(map.contains("src/App.tsx"));
	assert!(!map.contains("増やす"), "元のソースの中身が入っています");
	assert_eq!(build.matches("\"sha256\"").count(), FILES.len());

	for text in [&map, &build] {
		assert!(!text.contains(app.to_str().unwrap()));
	}

	let inside = sandbox.ruvo(&[&args[..], &["dist/web/symbols"]].concat());

	assert!(!inside.status.success());
	assert!(sandbox.package() == plain);
}

/// 圧縮を止めても、依存パッケージのソースマップ指定などが配布されない。
#[test]
#[ignore = "実際の wasm をビルドする"]
fn unminified_web_package_has_no_development_data() {
	let sandbox = Sandbox::new();

	sandbox.write(
		"ruvo.config.ts",
		"export default { build: { minify: false } };\n",
	);
	success(&sandbox.build());

	assert_clean(&sandbox, SEPARATE);
}

/// 依存クレートやツールチェーンの場所から、ビルドした人のホームディレクトリが分からない。
#[test]
#[ignore = "実際の wasm をビルドする"]
fn web_package_has_no_cargo_paths() {
	let sandbox = Sandbox::new();

	success(&sandbox.build());

	let mut forbidden = Vec::new();

	for (variable, default) in [("CARGO_HOME", ".cargo"), ("RUSTUP_HOME", ".rustup")] {
		let path = std::env::var(variable)
			.unwrap_or_else(|_| format!("{}/{default}", std::env::var("HOME").unwrap()));

		if let Ok(real) = fs::canonicalize(&path) {
			forbidden.push(real.to_str().unwrap().to_string());
		}

		forbidden.push(path);
	}

	assert_absent(&sandbox.package(), &forbidden);
}

/// Linux の実行ファイルに、記号と、ビルドした場所のパスが残らない。同梱の C のコードも含む。
#[cfg(target_os = "linux")]
#[test]
#[ignore = "実際の Linux ホストをビルドする"]
fn linux_package_has_no_build_paths() {
	let sandbox = Sandbox::new();
	let app = sandbox.app();

	success(&sandbox.ruvo(&["build", "linux", "--root", app.to_str().unwrap()]));

	let folder = app.join("dist/linux");
	let mut files = BTreeMap::new();

	for name in ["Ruvo", "resources/application.js"] {
		files.insert(name.to_string(), fs::read(folder.join(name)).unwrap());
	}

	let mut forbidden = vec![std::env::var("HOME").unwrap() + "/"];

	for path in [sandbox.dir.path().to_path_buf(), source(), test_home()] {
		forbidden.push(path.to_str().unwrap().to_string());
	}

	forbidden.push("X-Ruvo-Dev".to_string());
	forbidden.push("__ruvo/dev.json".to_string());
	forbidden.push(".symtab".to_string());
	assert_absent(&files, &forbidden);
}

/// ホットリロードで状態を引き継ぐためのキーは、配布用の JS に不要。
#[test]
#[ignore = "実際の wasm をビルドする"]
fn web_package_has_no_hot_reload_keys() {
	let sandbox = Sandbox::new();

	success(&sandbox.build());

	let files = sandbox.package();
	let application = &files["application.js"];

	// 圧縮の有無で引用符が変わるので、3 種類とも調べる。
	let found: Vec<String> = ["src/App.tsx#App", "tally"]
		.iter()
		.flat_map(|key| ['"', '\'', '`'].map(|quote| format!("{quote}{key}{quote}")))
		.filter(|key| contains(application, key))
		.collect();

	assert!(found.is_empty(), "{found:?} が残っています");
}

/// 型や構文の誤りでは前の成果物を残し、直せば同じ場所へビルドし直せる。
#[test]
#[ignore = "実際の wasm をビルドする"]
fn failed_build_keeps_the_previous_package_and_can_be_retried() {
	let sandbox = Sandbox::new();

	success(&sandbox.build());

	let first = sandbox.package();

	// 型の誤りと構文の誤りは、それぞれファイルと行を示す。
	let broken = [
		(APP.replace("state(0)", "state<string>(0)"), "App.tsx(6,"),
		(APP.replace("</View>", ""), "App.tsx:14:"),
	];

	for (text, location) in broken {
		sandbox.write("src/App.tsx", &text);
		let output = sandbox.build();

		assert!(!output.status.success());
		assert!(log(&output).contains(location), "{}", log(&output));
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
