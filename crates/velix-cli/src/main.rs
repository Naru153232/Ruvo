//! `velix` コマンドの入口と引数の定義。

mod cache;
mod config;
mod dev;
mod devices;
mod diagnostic;
mod doctor;
mod listener;
mod package;
mod platform;
mod project;
mod server;
mod typecheck;
mod verification;
mod watch;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

use platform::{LaunchOptions, Platform};

/// コマンドライン全体。
#[derive(Parser)]
#[command(name = "velix", version, about = "Velix の開発ツール")]
struct Cli {
	#[command(subcommand)]
	command: Command,
	/// Velix のソースの場所（省略時は、この velix をビルドした場所）
	#[arg(long, env = "VELIX_SOURCE", global = true)]
	source: Option<PathBuf>,
}

/// サブコマンド。
#[derive(Subcommand)]
enum Command {
	/// カウンター付きのプロジェクトを作成する
	Create { name: PathBuf },
	/// 既存ディレクトリにカウンター付きの雛形を作成する
	Init {
		#[arg(long, default_value = ".")]
		root: PathBuf,
	},
	/// 型検査後、ウィンドウを開かずに画面を描いてボタンや表示をテストする
	Test(verification::Test),
	/// 変換したファイルと配布用 JavaScript の容量を表示する
	Inspect {
		#[command(flatten)]
		project: verification::Project,
		#[arg(long)]
		json: bool,
	},
	/// 型検査と描画を除いたアプリの変換時間を計測する
	Benchmark {
		#[command(flatten)]
		project: verification::Project,
		#[arg(long, default_value_t = 30, value_parser = clap::value_parser!(u32).range(1..=10000))]
		iterations: u32,
		#[arg(long)]
		json: bool,
	},
	/// 標準の配布先 dist のうち、生成後に変更されていないものを削除する
	Clean {
		platform: Option<Platform>,
		#[arg(long, default_value = ".")]
		root: PathBuf,
		/// 削除せず、対象を表示する
		#[arg(long)]
		dry_run: bool,
	},
	/// キャッシュ済みのホストと容量を表示する
	Cache {
		platform: Option<Platform>,
		/// すべての成果物を保存時のハッシュと照合する
		#[arg(long)]
		verify: bool,
		#[arg(long)]
		json: bool,
	},
	/// 未使用の宣言や戻り値の漏れも含めて TypeScript を検査する
	Lint(verification::Project),
	/// 利用可能な仮想端末の名前と識別子を表示する
	Devices {
		platform: Option<Platform>,
		#[arg(long)]
		json: bool,
	},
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
	/// 開発サーバーに接続しないアプリを作成する
	Build {
		platform: Platform,
		#[arg(long, default_value = ".")]
		root: PathBuf,
		#[arg(long, default_value = "src/App.tsx")]
		entry: String,
		/// プロジェクト内の出力ディレクトリ（省略時は dist/<platform>）
		#[arg(long)]
		out_dir: Option<PathBuf>,
		#[arg(long, value_enum)]
		optimize: Option<cache::Optimization>,
		/// 出力形式（Android は apk、macOS と iOS Simulator は app、Web は html）
		#[arg(long)]
		format: Option<String>,
	},
	/// CLI のバージョンを表示する
	Version,
	/// エンジンを事前コンパイルしてキャッシュに保存する
	Setup { platforms: Vec<Platform> },
	/// キャッシュのエンジンを起動し、保存のたびに画面を更新する
	Dev {
		/// 複数指定すると、1回の保存を全部に反映する
		platforms: Vec<Platform>,
		/// アプリのプロジェクト
		#[arg(long, default_value = ".")]
		root: PathBuf,
		/// 最初に実行するファイル（プロジェクトからの相対パス）
		#[arg(long, default_value = "src/App.tsx")]
		entry: String,
		/// 初回ビルドを禁止し、setup 済みの成果物だけを使う
		#[arg(long)]
		frozen: bool,
		#[command(flatten)]
		options: LaunchOptions,
	},
}

/// 失敗は1行で表示して終了コード 1 にする。
fn main() {
	if let Err(error) = run(Cli::parse()) {
		eprintln!("エラー: {error:#}");
		std::process::exit(1);
	}
}

/// サブコマンドを実行する。
fn run(cli: Cli) -> Result<()> {
	let source = cli
		.source
		.unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
	// 雛形の生成と診断は、Rust やソースが未導入の状態でも実行できる。
	let build_env = || -> Result<_> {
		let source = source
			.canonicalize()
			.with_context(|| format!("{} がありません", source.display()))?;
		let toolchain = cache::Toolchain::detect(&source)?;
		Ok((source, cache::velix_home()?, toolchain))
	};

	match cli.command {
		Command::Create { name } => return project::create(&name, &source),
		Command::Clean {
			root,
			platform,
			dry_run,
		} => return package::clean(&root, platform, dry_run),
		Command::Cache {
			platform,
			verify,
			json,
		} => return cache::list(&cache::velix_home()?, platform, verify, json),
		Command::Lint(project) => return project::lint(&project.root, &source, &project.entry),
		Command::Init { root } => return project::init(&root, &source),
		Command::Test(test) => {
			let (source, home, toolchain) = build_env()?;
			let (_, files) = test.project.checked(&source)?;
			let target = prepare(
				&home,
				&source,
				&toolchain,
				Platform::Headless,
				test.frozen,
				&LaunchOptions::default(),
			)?;
			return test.run(&target.artifact, files);
		}
		Command::Inspect { project, json } => return project.inspect(&source, json),
		Command::Benchmark {
			project,
			iterations,
			json,
		} => return project.benchmark(&source, iterations, json),
		Command::Check { root, entry } => return project::check(&root, &source, &entry),
		Command::Devices { platform, json } => return devices::list(platform, json),
		Command::Doctor { platform, json } => return doctor::run(&source, platform, json),
		Command::Build {
			platform,
			root,
			entry,
			out_dir,
			optimize,
			format,
		} => {
			let mut config = config::Config::load(&root)?;
			config.check_platform(platform)?;
			package::check_format(platform, format.as_deref())?;
			if let Some(optimize) = optimize {
				config.build.optimize = optimize;
			}
			let (source, home, toolchain) = build_env()?;
			let request = package::Request {
				platform,
				root,
				entry,
				out_dir,
				config,
			};
			request.build(&source, &home, &toolchain)?;
		}
		Command::Version => println!("velix {}", env!("CARGO_PKG_VERSION")),
		Command::Setup { platforms } => {
			let (source, home, toolchain) = build_env()?;
			for platform in config::Config::default().targets(platforms)? {
				let driver = platform.driver(None)?;
				match cache::setup(&home, &source, &toolchain, driver.as_ref())? {
					cache::Setup::Cached(path) => println!("準備済みです: {}", path.display()),
					cache::Setup::Built(path) => println!("保存しました: {}", path.display()),
				}
			}
		}
		Command::Dev {
			platforms,
			root,
			entry,
			frozen,
			mut options,
		} => {
			let config = config::Config::load(&root)?;
			options.skip_browser = !config.development.open_browser && options.browser.is_none();
			let platforms = config.targets(platforms)?;
			let (source, home, toolchain) = build_env()?;
			let targets = platforms
				.into_iter()
				.map(|platform| prepare(&home, &source, &toolchain, platform, frozen, &options))
				.collect::<Result<Vec<_>>>()?;
			let root = root
				.canonicalize()
				.with_context(|| format!("{} がありません", root.display()))?;
			dev::run(
				&root,
				&source,
				&entry,
				&targets,
				&options,
				config.development,
			)?;
		}
	}
	Ok(())
}

/// キャッシュが有効なら再利用し、明示的に禁止していなければ初回だけ準備する。
fn prepare(
	home: &Path,
	source: &Path,
	toolchain: &cache::Toolchain,
	platform: Platform,
	frozen: bool,
	options: &LaunchOptions,
) -> Result<dev::Target> {
	let driver = platform.driver(Some(options))?;
	let build = driver.build(toolchain)?;
	let key = cache::engine_key(source, toolchain, &build)?;
	let artifact = match cache::lookup(home, &build, &key) {
		Some(path) => path,
		None if frozen => anyhow::bail!(
			"キャッシュがありません。velix setup {} を実行してください",
			platform.name()
		),
		None => {
			eprintln!("{} のエンジンを準備します", platform.name());
			match cache::setup(home, source, toolchain, driver.as_ref())? {
				cache::Setup::Cached(path) | cache::Setup::Built(path) => path,
			}
		}
	};
	Ok(dev::Target { driver, artifact })
}
