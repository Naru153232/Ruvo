//! プロジェクトの雛形生成と、実行前の型・構文検査を担当する。

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use anyhow::{Context, Result, bail, ensure};
use velix_compiler::Compiler;

const APP: &str = include_str!("../../../examples/counter/src/App.tsx");
/// 作成したアプリで AI と人が読む書き方の早見表。
const GUIDE: &str = include_str!("../../../docs/ai-guide.md");
const DECLARATIONS: &str = include_str!("../../../examples/counter/src/velix.d.ts");
const CSS: &str = include_str!("../../../examples/counter/src/App.css");
const CONFIG: &str = include_str!("../../../examples/counter/tsconfig.json");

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
		"プロジェクト名には英数字で始まる英数字・-・_（100 字まで）を使い、予約名を避けてください"
	);
	Ok(name)
}

/// 既存のディレクトリやリンクは上書きしない。生成した型情報は IDE からも直接参照できる。
pub fn create(root: &Path, source: &Path) -> Result<()> {
	let name = name_of(root)?;

	fs::create_dir(root).with_context(|| {
		format!(
			"{} を作成できません。存在するファイルを避け、親ディレクトリを確認してください",
			root.display()
		)
	})?;
	populate(root, name, source)
}

/// 既存フォルダでは衝突をすべて確認してから生成し、既存の .gitignore と AGENTS.md には触れない。
pub fn init(root: &Path, source: &Path) -> Result<()> {
	let root = root
		.canonicalize()
		.context("既存のディレクトリを指定してください")?;

	ensure!(root.is_dir(), "ディレクトリを指定してください");

	for name in ["src", "types", "tsconfig.json", "package.json"] {
		match root.join(name).symlink_metadata() {
			Err(err) if err.kind() == std::io::ErrorKind::NotFound => (),
			Ok(_) => bail!("{name} は既にあります。既存のファイルは上書きしません"),
			Err(err) => return Err(err.into()),
		}
	}

	let name = name_of(&root).unwrap_or("velix-app");

	populate(&root, name, source)
}

/// 新しいプロジェクトのアプリと SDK の型を同じ版から生成する。
fn populate(root: &Path, name: &str, source: &Path) -> Result<()> {
	fs::create_dir(root.join("src"))?;
	fs::create_dir(root.join("types"))?;
	let config = CONFIG.replace("../../packages/velix/src/", "./types/velix/");
	let package = format!(
		"{{\n\t\"name\": \"{}\",\n\t\"private\": true,\n\t\"devDependencies\": {{\n\t\t\"typescript\": \"5.9.3\"\n\t}}\n}}\n",
		name.to_ascii_lowercase()
	);

	// リポジトリ内の文書への相対リンクは、作成先では辿れないため文字だけにする。
	let guide = GUIDE.replace("[CSS 対応表](css-compatibility.md)", "Velix の CSS 対応表");

	for (file, text) in [
		("src/App.tsx", APP),
		("src/App.css", CSS),
		("src/velix.d.ts", DECLARATIONS),
		("AGENTS.md", guide.as_str()),
		("tsconfig.json", config.as_str()),
		("package.json", package.as_str()),
		(
			".gitignore",
			".velix/\n*.velix-lock\nnode_modules/\ndist/\n.DS_Store\n.env\n",
		),
	] {
		if matches!(file, ".gitignore" | "AGENTS.md") && root.join(file).symlink_metadata().is_ok()
		{
			continue;
		}

		File::create_new(root.join(file))?.write_all(text.as_bytes())?;
	}

	write_sdk(root)?;
	println!("{} を作成しました。", root.display());

	crate::doctor::report_missing(root, source);

	let target = if cfg!(target_os = "macos") {
		"macos"
	} else {
		"web"
	};

	println!(
		"次は {} に移動し、velix check と velix dev {target} を実行します。",
		root.display()
	);
	Ok(())
}

/// 検査用の公式 TypeScript をアプリ側、Velix の開発環境の順に探す。
pub fn typescript_module(root: &Path, source: &Path) -> Option<std::path::PathBuf> {
	[root.to_path_buf(), source.join("packages/velix")]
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
pub fn checked(root: &Path, source: &Path, entry: &str) -> Result<velix_compiler::UpdateSet> {
	Ok(inspected(root, source, entry)?.0)
}

/// inspect はビルドと同じ変換から得た UI の集計を使う。
pub fn inspected(
	root: &Path,
	source: &Path,
	entry: &str,
) -> Result<(velix_compiler::UpdateSet, velix_compiler::UiReport)> {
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
	root.join(".velix/cache/compiler")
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
) -> Result<(velix_compiler::UpdateSet, velix_compiler::UiReport)> {
	let root = root
		.canonicalize()
		.context("アプリのディレクトリを指定してください")?;
	let config = root.join("tsconfig.json");

	ensure!(
		config.is_file(),
		"{} がありません。--root でアプリを指定してください",
		config.display()
	);
	// 型検査が読むので、ネイティブコードの宣言を先に用意する。
	velix_compiler::write_native_types(&root)?;

	// 前回の型検査の記録を使い、変わったファイルとその影響先だけを調べ直す。
	// 記録の照合は TypeScript が行う。指定の違う lint とは別のファイルにする。
	let record = root.join(".velix/cache").join(if flags.is_empty() {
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

		return Err(velix_compiler::Diagnostics(vec![problem]).into());
	}

	let ui = compiler.ui_summary().cloned().unwrap_or_default();
	let checked = checker
		.and_then(Child::wait_with_output)
		.context("TypeScript を起動できません。Node.js と npm install を確認してください")?;

	let output = type_errors(&String::from_utf8_lossy(&checked.stdout));

	if !checked.status.success() {
		// 表示は呼び出し元で行う。`--json` では位置を分けて返す。
		return Err(crate::report::TypeErrors::parse(&root, output).into());
	}

	eprint!("{output}");

	crate::styles::report(&root, &update.styles);
	eprintln!(
		"検査成功 • モジュール {} 件、CSS {} 件",
		update.modules.len(),
		update.styles.len()
	);
	Ok((update, ui))
}

/// 配布物と同じ一括置換を使い、型の一部だけが新しくなる状態を避ける。
fn write_sdk(root: &Path) -> Result<()> {
	let output = crate::output::Output::new(root, Path::new("types/velix"))?;
	let stage = output.staging();

	fs::create_dir(&stage)?;
	fs::write(
		stage.join("config.ts"),
		include_str!("../../../packages/velix/src/config.ts"),
	)?;

	for (_, file, text) in velix_compiler::SDK_SOURCES {
		File::create_new(stage.join(file))?.write_all(text.as_bytes())?;
	}

	output.publish()?;
	Ok(())
}

/// インストール済み CLI とアプリの型をそろえる。アプリの実装や npm の依存には触れない。
pub fn upgrade(root: &Path) -> Result<()> {
	let root = root.canonicalize()?;

	ensure!(
		root.join("tsconfig.json").is_file() && root.join("types/.velix.velix-sha256").is_file(),
		"このプロジェクトには SDK の生成記録がありません。velix create / init で作成したプロジェクトを指定してください"
	);
	write_sdk(&root)?;
	println!(
		"types/velix を SDK {} に更新しました",
		env!("CARGO_PKG_VERSION")
	);
	Ok(())
}

/// TypeScript の言語サービスをローカルで起動する。
pub fn format(root: &Path, source: &Path, check: bool) -> Result<()> {
	let module =
		typescript_module(root, source).context("npm install で TypeScript を導入してください")?;
	let status = Command::new("node")
		.args(["-e", include_str!("format.cjs")])
		.arg(module)
		.arg(if check { "check" } else { "write" })
		.current_dir(root)
		.status()
		.context("Node.js を起動できません")?;

	ensure!(status.success(), "整形結果を確認してください");
	Ok(())
}
