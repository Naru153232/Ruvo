//! プロジェクトの雛形生成と、実行前の型・構文検査を担当する。

use crate::language::{self, Language};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use anyhow::{Context, Result, bail, ensure};
use ruvo_compiler::Compiler;

/// 雛形の画面。表示言語に合わせて選ぶ。
const APP: &str = include_str!("../template/App.tsx");
const APP_JAPANESE: &str = include_str!("../template/App.ja.tsx");
/// 作成したアプリで AI と人が読む書き方の早見表。
const GUIDE: &str = include_str!("../../../docs/ai-guide.md");
const CSS: &str = include_str!("../template/App.module.css");
/// 雛形の画面に表示するロゴ。
const LOGO: &str = include_str!("../template/assets/logo.svg");
/// 雛形の画面に表示するマスコットのきつね。
const MASCOT: &str = include_str!("../template/assets/mascot.svg");
const CONFIG: &str = include_str!("../../../examples/counter/tsconfig.json");
/// アプリ内で SDK を置く場所。
const PACKAGE_DIR: &str = "node_modules/ruvo";
/// 以前の版が型を置いていた場所。
const LEGACY_DIR: &str = "types/ruvo";

/// 作成するアプリの設定。ID と名前はフォルダ名から決める。
fn app_config(name: &str) -> String {
	// ID に使えるのは英字で始まる英数字だけ。
	let mut id: String = name
		.chars()
		.filter(char::is_ascii_alphanumeric)
		.collect::<String>()
		.to_ascii_lowercase();

	if !id.starts_with(|c: char| c.is_ascii_alphabetic()) {
		id.insert_str(0, "app");
	}

	// 表示名は 60 文字まで。name_of を通った名前は ASCII だけになる。
	let title = &name[..name.len().min(60)];
	let lines = match language::current() {
		Language::English => [
			"App settings. Every item is optional.",
			"App ID for iOS, Android, Windows and macOS. Change it to your own domain before publishing.",
			"Signing for distribution. Without it, only local test builds are signed. Passwords go in environment variables.",
		],
		Language::Japanese => [
			"アプリの設定。どの項目も省略できます。",
			"iOS、Android、Windows、macOS 共通のアプリ ID。公開する前に、自分のドメインを逆順にした形へ変えます。",
			"配布用の署名。書かなければ手元で試す署名だけになります。合言葉は環境変数で渡します。",
		],
	};

	format!(
		"// {}
import {{ defineConfig }} from \"ruvo/config\";

export default defineConfig({{
	// {}
	appId: \"com.ruvo.{id}\",
	name: \"{title}\",
	version: \"0.1.0\",
	buildNumber: 1,

	// ios: {{ permissions: {{ camera: \"...\" }}, infoPlist: {{ NSMicrophoneUsageDescription: \"...\" }} }},
	// android: {{ orientation: \"portrait\" }},
	// web: {{ description: \"...\" }},

	// {}
	// signing: {{
	// 	android: {{ keystore: \"upload.jks\", keyAlias: \"upload\" }},
	// 	ios: {{ identity: \"Apple Distribution: ...\", provisioningProfile: \"app.mobileprovision\" }},
	// 	macos: {{ identity: \"Developer ID Application: ...\" }},
	// 	windows: {{ thumbprint: \"...\" }},
	// }},
}});
",
		lines[0], lines[1], lines[2]
	)
}

/// パスの末尾だけをアプリ名とし、Windows でも利用できる名前に限定する。
fn name_of(root: &Path) -> Result<&str> {
	let name = root.file_name().and_then(|v| v.to_str()).unwrap_or("");
	let valid = name
		.as_bytes()
		.first()
		.is_some_and(u8::is_ascii_alphanumeric)
		&& name.len() <= 100
		&& name
			.bytes()
			.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'));
	let upper = name.to_ascii_uppercase();
	let reserved = matches!(upper.as_str(), "CON" | "AUX" | "PRN" | "NUL")
		|| ["LPT", "COM"].iter().any(|prefix| {
			upper
				.strip_prefix(prefix)
				.is_some_and(|s| matches!(s.as_bytes(), [b'1'..=b'9']))
		});

	ensure!(
		valid && !reserved,
		"Project names use letters, digits, - and _ starting with a letter or digit (up to 100), and must not be reserved"
	);
	Ok(name)
}

/// 既存のディレクトリやリンクは上書きしない。部品と型は node_modules/ruvo から IDE も参照する。
pub fn create(root: &Path, source: &Path) -> Result<()> {
	let name = name_of(root)?;

	fs::create_dir(root).with_context(|| {
		format!(
			"Cannot create {}. Avoid existing files and check the parent directory",
			root.display()
		)
	})?;
	populate(root, name, source)
}

/// 既存フォルダでは衝突をすべて確認してから生成し、既存の .gitignore、AGENTS.md、設定には触れない。
pub fn init(root: &Path, source: &Path) -> Result<()> {
	let root = root
		.canonicalize()
		.context("Specify an existing directory")?;

	ensure!(root.is_dir(), "Specify a directory");

	for name in ["src", "tsconfig.json", "package.json"] {
		match root.join(name).symlink_metadata() {
			Err(err) if err.kind() == std::io::ErrorKind::NotFound => (),
			Ok(_) => bail!("{name} already exists. Existing files are not overwritten"),
			Err(err) => return Err(err.into()),
		}
	}

	let name = name_of(&root).unwrap_or("ruvo-app");

	populate(&root, name, source)
}

/// 雛形の CSS のコメントを英語にする。スタイルは言語で変わらない。
fn english_css() -> String {
	[
		(
			"最初の画面のスタイル。明るい配色と暗い配色の両方に対応する。",
			"Styles of the first screen, for both light and dark color schemes.",
		),
		(
			"横向きの低い画面では、縦の大きさを詰める。",
			"On short landscape screens, take less vertical space.",
		),
		(
			"縦が短い画面では、マスコットと間隔を小さくする。",
			"On short screens, make the mascot and the gaps smaller.",
		),
	]
	.into_iter()
	.fold(CSS.to_owned(), |css, (japanese, english)| {
		css.replace(japanese, english)
	})
}

/// 新しいプロジェクトのアプリと npm パッケージ `ruvo` の依存を同じ版で生成する。
fn populate(root: &Path, name: &str, source: &Path) -> Result<()> {
	fs::create_dir_all(root.join("src/assets"))?;
	let config = CONFIG.replace("../../packages/ruvo/src/", "./node_modules/ruvo/src/");
	let package = format!(
		"{{\n\t\"name\": \"{}\",\n\t\"private\": true,\n\t\"dependencies\": {{\n\t\t\"ruvo\": \"npm:@ruvodev/core@{}\"\n\t}},\n\t\"devDependencies\": {{\n\t\t\"typescript\": \"5.9.3\"\n\t}}\n}}\n",
		name.to_ascii_lowercase(),
		env!("CARGO_PKG_VERSION")
	);

	// 画面の文言とコメントは、CLI の表示言語に合わせる。
	let (app, css) = match language::current() {
		Language::English => (APP, english_css()),
		Language::Japanese => (APP_JAPANESE, CSS.to_owned()),
	};

	// リポジトリ内の文書への相対リンクは、作成先では辿れないため文字だけにする。
	let guide = GUIDE.replace("[CSS 対応表](css-compatibility.md)", "Ruvo の CSS 対応表");

	let settings = app_config(name);

	for (file, text) in [
		("ruvo.config.ts", settings.as_str()),
		("src/App.tsx", app),
		("src/App.module.css", css.as_str()),
		("src/assets/logo.svg", LOGO),
		("src/assets/mascot.svg", MASCOT),
		("AGENTS.md", guide.as_str()),
		("tsconfig.json", config.as_str()),
		("package.json", package.as_str()),
		(
			".gitignore",
			".ruvo/\n*.ruvo-lock\nnode_modules/\ndist/\n.DS_Store\n.env\n",
		),
	] {
		if matches!(file, ".gitignore" | "AGENTS.md" | "ruvo.config.ts")
			&& root.join(file).symlink_metadata().is_ok()
		{
			continue;
		}

		File::create_new(root.join(file))?.write_all(text.as_bytes())?;
	}

	// 先に npm install していた場合は、そちらをそのまま使う。
	if root.join("node_modules/ruvo").symlink_metadata().is_err() {
		write_sdk(root, PACKAGE_DIR)?;
	}

	println!("Created {}.", root.display());

	crate::doctor::report_missing(root, source);

	let target = if cfg!(target_os = "macos") {
		"macos"
	} else {
		"web"
	};

	println!(
		"Next, go to {} and run ruvo check and ruvo dev {target}.",
		root.display()
	);
	Ok(())
}

/// 検査用の公式 TypeScript をアプリ側、Ruvo の開発環境の順に探す。
pub fn typescript_module(root: &Path, source: &Path) -> Option<std::path::PathBuf> {
	[root.to_path_buf(), source.join("packages/ruvo")]
		.into_iter()
		.map(|base| base.join("node_modules/typescript"))
		.find(|module| module.join("bin/tsc").is_file())
		.and_then(|module| module.canonicalize().ok())
}

/// ローカルに TypeScript がなければ PATH の tsc を使う。自動ダウンロードは行わない。
pub fn typescript(root: &Path, source: &Path) -> Command {
	if let Some(module) = typescript_module(root, source) {
		let mut node = Command::new("node");

		node.arg(module.join("bin/tsc"));
		return node;
	}

	Command::new(if cfg!(windows) { "tsc.cmd" } else { "tsc" })
}

/// 型検査に必要な実行環境がそろっているか確認する。
pub fn has_typescript(root: &Path, source: &Path) -> bool {
	typescript(root, source)
		.arg("--version")
		.output()
		.is_ok_and(|out| out.status.success())
}

/// 依存解決と CSS を Rust で検査し、型検査ではユーザーのビルド成果物を生成しない。
pub fn check(root: &Path, source: &Path, entry: &str) -> Result<()> {
	crate::config::Config::load(root)?;
	checked(root, source, entry).map(|_| ())
}

/// 配布処理でも、型検査した直後の変換結果をそのまま使う。
pub fn checked(root: &Path, source: &Path, entry: &str) -> Result<ruvo_compiler::UpdateSet> {
	Ok(inspected(root, source, entry)?.0)
}

/// inspect はビルドと同じ変換から得た UI の集計を使う。
pub fn inspected(
	root: &Path,
	source: &Path,
	entry: &str,
) -> Result<(ruvo_compiler::UpdateSet, ruvo_compiler::UiReport)> {
	validate(root, source, entry, &[])
}

/// 通常の型検査に、保守性のための追加の診断を有効にする。
pub fn lint(root: &Path, source: &Path, entry: &str) -> Result<()> {
	crate::config::Config::load(root)?;
	validate(
		root,
		source,
		entry,
		&[
			"--noUnusedLocals",
			"--noUnusedParameters",
			"--noImplicitReturns",
			"--noFallthroughCasesInSwitch",
		],
	)
	.map(drop)
}

/// 変換結果の保存先。消しても次の変換で作り直す。
pub fn compiler_cache(root: &Path) -> PathBuf {
	root.join(".ruvo/cache/compiler")
}

/// アプリに入る npm パッケージの、確認した方がよい処理を知らせる。ビルドは止めない。
fn report_packages(compiler: &Compiler) {
	for package in compiler.package_report() {
		eprintln!("Check this package: {} {}", package.name, package.version);

		for (finding, file) in package.findings {
			eprintln!("  - {finding} [{file}]");
		}
	}
}

/// 設定ファイルの構文が壊れていると、後に並ぶ型エラーは原因ではないので、設定の行だけを返す。
fn type_errors(output: &str) -> String {
	let config: Vec<&str> = output
		.lines()
		.filter(|line| line.contains("tsconfig.json(") && line.contains(": error TS1"))
		.collect();

	if config.is_empty() {
		return output.to_string();
	}

	config.join("\n") + "\n"
}

/// CSS、依存グラフと TypeScript を検査し、変換済みモジュールを返す。
fn validate(
	root: &Path,
	source: &Path,
	entry: &str,
	flags: &[&str],
) -> Result<(ruvo_compiler::UpdateSet, ruvo_compiler::UiReport)> {
	let root = root.canonicalize().context("Specify the app directory")?;
	let config = root.join("tsconfig.json");

	ensure!(
		config.is_file(),
		"{} does not exist. Point --root to the app",
		config.display()
	);
	// 型検査が読むので、ネイティブコードの宣言を先に用意する。
	ruvo_compiler::write_native_types(&root)?;

	// 前回の型検査の記録を使い、変わったファイルとその影響先だけを調べ直す。
	// 記録の照合は TypeScript が行う。指定の違う lint とは別のファイルにする。
	let record = root.join(".ruvo/cache").join(if flags.is_empty() {
		"typecheck.tsbuildinfo"
	} else {
		"lint.tsbuildinfo"
	});
	// 型検査は別プロセスで進むので、先に起動して変換と重ねる。
	let checker = typescript(&root, source)
		.args(flags)
		.args(["--noEmit", "--incremental", "--tsBuildInfoFile"])
		.arg(record)
		.args(["--pretty", "false", "-p"])
		.arg(config)
		.stdout(Stdio::piped())
		.spawn();
	let mut compiler = Compiler::new(&root, entry).with_cache(compiler_cache(&root));
	let update = match compiler.build_all() {
		Ok(update) => update,
		Err(error) => {
			// 変換の失敗を先に知らせるため、型検査は待たずに終了させる。
			if let Ok(mut checker) = checker {
				let _ = checker.kill();
				let _ = checker.wait();
			}

			return Err(error.into());
		}
	};

	// 変換できても、入口が画面を返さなければ空の画面になるため、ここで止める。
	if let Some(problem) = compiler.entry_problem() {
		if let Ok(mut checker) = checker {
			let _ = checker.kill();
			let _ = checker.wait();
		}

		return Err(ruvo_compiler::Diagnostics(vec![problem]).into());
	}

	let ui = compiler.ui_summary().cloned().unwrap_or_default();
	let checked = checker
		.and_then(Child::wait_with_output)
		.context("Cannot start TypeScript. Check Node.js and npm install")?;

	let output = type_errors(&String::from_utf8_lossy(&checked.stdout));

	if !checked.status.success() {
		// 表示は呼び出し元で行う。`--json` では位置を分けて返す。
		return Err(crate::report::TypeErrors::parse(&root, output).into());
	}

	eprint!("{output}");

	crate::styles::report(&root, &update.styles);
	report_packages(&compiler);
	eprintln!(
		"Check passed • {} modules, {} CSS files",
		update.modules.len(),
		update.styles.len()
	);
	Ok((update, ui))
}

/// 配布物と同じ一括置換を使い、型の一部だけが新しくなる状態を避ける。
///
/// `npm install` の前でもエディターと型検査が動くように、CLI に埋め込んだ SDK を
/// npm の `ruvo` と同じ構成で置く。
fn write_sdk(root: &Path, relative: &str) -> Result<()> {
	let output = crate::output::Output::new(root, Path::new(relative))?;
	let stage = output.staging();
	// 以前の構成（types/ruvo）はソースを直下に、npm の構成は src/ に置く。
	let sources = if relative == PACKAGE_DIR {
		stage.join("src")
	} else {
		stage.clone()
	};

	fs::create_dir(&stage)?;

	if relative == PACKAGE_DIR {
		fs::create_dir(&sources)?;
		// アプリは "ruvo": "npm:@ruvodev/core@版" の別名で依存する。名前が違うと、
		// npm install が仮置きをレジストリの `ruvo` とみなして 404 で失敗する。
		let manifest = include_str!("../../../packages/ruvo/package.json").replacen(
			"\"name\": \"ruvo\"",
			"\"name\": \"@ruvodev/core\"",
			1,
		);

		fs::write(stage.join("package.json"), manifest)?;
	}

	fs::write(
		sources.join("config.ts"),
		include_str!("../../../packages/ruvo/src/config.ts"),
	)?;

	// 型だけのファイルは変換の対象ではないので、SDK_SOURCES に含まれない。
	fs::write(
		sources.join("env.d.ts"),
		include_str!("../../../packages/ruvo/src/env.d.ts"),
	)?;

	for (_, file, text) in ruvo_compiler::SDK_SOURCES {
		File::create_new(sources.join(file))?.write_all(text.as_bytes())?;
	}

	output.publish()?;
	Ok(())
}

/// package.json が npm の `ruvo` に依存しているか調べる。
fn depends_on_package(root: &Path) -> bool {
	fs::read_to_string(root.join("package.json"))
		.ok()
		.and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
		.is_some_and(|package| package["dependencies"]["ruvo"].is_string())
}

/// インストール済み CLI とアプリの型をそろえる。アプリの実装や package.json には触れない。
pub fn upgrade(root: &Path) -> Result<()> {
	let root = root.canonicalize()?;
	let version = env!("CARGO_PKG_VERSION");

	ensure!(
		root.join("tsconfig.json").is_file(),
		"tsconfig.json is missing. Point to a project created with ruvo init"
	);

	// types/ruvo を持つ以前のプロジェクトは、同じ場所を更新する。
	if root.join("types/.ruvo.ruvo-sha256").is_file() {
		write_sdk(&root, LEGACY_DIR)?;
		println!("Updated types/ruvo to SDK {version}");
		return Ok(());
	}

	ensure!(
		depends_on_package(&root),
		"package.json does not depend on ruvo. Point to a project created with ruvo init"
	);
	write_sdk(&root, PACKAGE_DIR).with_context(|| {
		format!(
			"A ruvo installed by npm is not replaced. Run npm install ruvo@npm:@ruvodev/core@{version}"
		)
	})?;
	println!(
		"Updated node_modules/ruvo to SDK {version}. Also set ruvo in package.json to npm:@ruvodev/core@{version}"
	);
	Ok(())
}

/// TypeScript の言語サービスをローカルで起動する。
pub fn format(root: &Path, source: &Path, check: bool) -> Result<()> {
	let module = typescript_module(root, source).context("Install TypeScript with npm install")?;
	let status = Command::new("node")
		.args(["-e", include_str!("format.cjs")])
		.arg(module)
		.arg(if check { "check" } else { "write" })
		.arg(match language::current() {
			Language::English => "en",
			Language::Japanese => "ja",
		})
		.current_dir(root)
		.status()
		.context("Cannot start Node.js")?;

	ensure!(status.success(), "Check the formatting result");
	Ok(())
}
