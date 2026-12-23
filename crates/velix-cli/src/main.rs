mod cache;
mod compile;
mod dev;
mod passthrough;
mod platform;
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

fn main() {
    if let Err(error) = run(Cli::parse()) {
        eprintln!("エラー: {error:#}");
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<()> {
    let source = cli
        .source
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let source = source
        .canonicalize()
        .with_context(|| format!("{} がありません", source.display()))?;
    let home = cache::velix_home()?;
    let toolchain = cache::Toolchain::detect(&source)?;

    match cli.command {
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
