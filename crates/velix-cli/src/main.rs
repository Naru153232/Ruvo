//! `velix` コマンドの入口と引数の定義。

mod args;
mod branding;
mod cache;
mod config;
mod dev;
mod devices;
mod diagnostic;
mod doctor;
mod last;
mod listener;
mod optimize;
mod output;
mod package;
mod platform;
mod project;
mod server;
mod styles;
mod typecheck;
mod verification;
mod watch;

use std::path::Path;

use anyhow::{Context, Result};
use args::{Cli, Command};
use clap::Parser;

use platform::{LaunchOptions, Platform};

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
		let home = cache::velix_home()?;
		let lease = cache::active(&home)?;

		Ok((source, home, toolchain, lease))
	};

	match cli.command {
		Command::Create { name } => return project::create(&name, &source),
		Command::Clean {
			root,
			platform,
			dry_run,
		} => return package::clean(&root, platform, dry_run),
		Command::Cache(options) => return options.run(&cache::velix_home()?),
		Command::Format { root, check } => return project::format(&root, &source, check),
		Command::Upgrade { root } => return project::upgrade(&root),
		Command::Lint(project) => return project::lint(&project.root, &source, &project.entry),
		Command::Init { root } => return project::init(&root, &source),
		Command::Test(test) => {
			let (source, home, toolchain, _lease) = build_env()?;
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

			let (source, home, toolchain, _lease) = build_env()?;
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
			let (source, home, toolchain, _lease) = build_env()?;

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
			let mut last = last::Last::load(cache::velix_home().ok(), &root);

			last.apply(&mut options);
			let platforms = config.targets(last.platforms(platforms, &config))?;
			let (source, home, toolchain, _lease) = build_env()?;
			let targets = platforms
				.iter()
				.map(|&platform| prepare(&home, &source, &toolchain, platform, frozen, &options))
				.collect::<Result<Vec<_>>>()?;

			last.save(&platforms, options.device.as_deref());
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
