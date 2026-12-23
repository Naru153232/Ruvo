//! Velix のサブコマンドと終了コードを管理する。

mod cache;
mod compile;
mod dev;
mod doctor;
mod passthrough;
mod platform;
mod project;
mod server;
mod watch;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

use platform::Platform;

#[derive(Parser)]
#[command(name = "velix", version, about = "Velix の開発ツール")]
struct Cli {
	#[command(subcommand)]
	command: Command,
	/// Velix のソースの場所（省略時は、この velix をビルドした場所）
	#[arg(long, env = "VELIX_SOURCE", global = true)]
	source: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Command {
	/// カウンター付きのプロジェクトを作成する
	Create { name: PathBuf },
	/// 開発ツールと SDK を診断する
	Doctor {
		platform: Option<Platform>,
		#[arg(long)]
		json: bool,
	},
	/// TypeScript の型、TSX と CSS、依存ファイルを検査する
	Check {
		#[arg(long, default_value = ".")]
		root: PathBuf,
		#[arg(long, default_value = "src/App.tsx")]
		entry: String,
	},
	/// CLI のバージョンを表示する
	Version,
	/// エンジンを事前コンパイルしてキャッシュに保存する
	Setup { platform: Option<Platform> },
	/// キャッシュのエンジンを起動し、保存のたびに画面を更新する
	Dev {
		platform: Platform,
		/// アプリのプロジェクト
		#[arg(long, default_value = ".")]
		root: PathBuf,
		/// 最初に実行するファイル（プロジェクトからの相対パス）
		#[arg(long, default_value = "src/App.tsx")]
		entry: String,
	},
}

/// CLI のエラーを標準エラー出力と終了コードに変換する。
fn main() {
	if let Err(error) = run(Cli::parse()) {
		eprintln!("エラー: {error:#}");
		std::process::exit(1);
	}
}

/// ビルドが不要なコマンドは Rust ツールチェーンの検出前に処理する。
fn run(cli: Cli) -> Result<()> {
	let source = cli
		.source
		.unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
	match cli.command {
		Command::Create { name } => return project::create(&name, &source),
		Command::Check { root, entry } => return project::check(&root, &source, &entry),
		Command::Doctor { platform, json } => return doctor::run(&source, platform, json),
		Command::Version => {
			println!("velix {}", env!("CARGO_PKG_VERSION"));
			return Ok(());
		}
		_ => {}
	}
	let source = source
		.canonicalize()
		.with_context(|| format!("{} がありません", source.display()))?;
	let home = cache::velix_home()?;
	let toolchain = cache::Toolchain::detect(&source)?;

	match cli.command {
		Command::Create { .. }
		| Command::Check { .. }
		| Command::Doctor { .. }
		| Command::Version => unreachable!(),
		Command::Setup { platform } => {
			let platform = match platform {
				Some(p) => p,
				None => platform::host_platform()?,
			};
			let build = platform.driver()?.build(&toolchain);
			match cache::setup(&home, &source, &toolchain, &build)? {
				cache::Setup::Cached(path) => println!("準備済みです: {}", path.display()),
				cache::Setup::Built(path) => println!("保存しました: {}", path.display()),
			}
		}
		Command::Dev {
			platform,
			root,
			entry,
		} => {
			let driver = platform.driver()?;
			let build = driver.build(&toolchain);
			// ここでは絶対にビルドしない。なければ setup を案内する。
			let key = cache::engine_key(&source, &toolchain, &build)?;
			let artifact = cache::lookup(&home, &build, &key).with_context(|| {
				format!(
					"エンジンの準備ができていません。先に `velix setup {}` を実行してください",
					platform.name()
				)
			})?;
			let root = root
				.canonicalize()
				.with_context(|| format!("{} がありません", root.display()))?;
			let mut compiler = passthrough::Passthrough::new(&root, &entry);
			dev::run(&root, driver.as_ref(), &artifact, &mut compiler)?;
		}
	}
	Ok(())
}
