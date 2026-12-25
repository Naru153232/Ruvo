//! npm の依存が足りないときに、利用者の代わりにインストールする。

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};
use serde_json::Value;

/// アプリの package.json。読めなければ `None`。
fn manifest(root: &Path) -> Option<Value> {
	let text = fs::read_to_string(root.join("package.json")).ok()?;

	serde_json::from_str(&text).ok()
}

/// package.json が TypeScript を依存に持つか調べる。持つなら、最初の実行で入る。
pub fn declares_typescript(root: &Path) -> bool {
	manifest(root).is_some_and(|package| {
		["dependencies", "devDependencies"]
			.iter()
			.any(|group| package[group]["typescript"].is_string())
	})
}

/// Ruvo のアプリで、まだ node_modules にない依存があるか調べる。
fn missing(root: &Path) -> bool {
	let Some(package) = manifest(root) else {
		return false;
	};

	if !package["dependencies"]["ruvo"].is_string() {
		return false;
	}

	let Ok(root) = root.canonicalize() else {
		return false;
	};

	["dependencies", "devDependencies"]
		.iter()
		.filter_map(|group| package[group].as_object())
		.flat_map(|group| group.keys())
		.any(|name| {
			// ワークスペースでは、親のフォルダーにまとめて置かれる。
			!root.ancestors().any(|folder| {
				folder
					.join("node_modules")
					.join(name)
					.join("package.json")
					.is_file()
			})
		})
}

/// ロックファイルから、アプリが使うパッケージ管理の道具を選ぶ。
fn manager(root: &Path) -> &'static str {
	let root = root.canonicalize().unwrap_or_else(|_| root.to_owned());

	for folder in root.ancestors() {
		for (lock, name) in [
			("package-lock.json", "npm"),
			("bun.lock", "bun"),
			("bun.lockb", "bun"),
			("pnpm-lock.yaml", "pnpm"),
			("yarn.lock", "yarn"),
		] {
			if folder.join(lock).is_file() {
				return name;
			}
		}
	}

	// ロックファイルがまだなければ、`bunx` などで起動した道具に合わせる。
	let agent = std::env::var("npm_config_user_agent").unwrap_or_default();

	["bun", "pnpm", "yarn"]
		.into_iter()
		.find(|name| agent.starts_with(&format!("{name}/")))
		.unwrap_or("npm")
}

/// パッケージ管理の道具を実行する。JSON の出力を壊さないように、表示は標準エラーへ出す。
fn run(root: &Path, name: &str, args: &[&str]) -> Result<()> {
	// Windows の npm などは .cmd なので、拡張子まで指定する。
	let program = match name {
		"bun" => name.to_string(),
		_ if cfg!(windows) => format!("{name}.cmd"),
		_ => name.to_string(),
	};
	let status = Command::new(program)
		.args(args)
		.current_dir(root)
		.stdout(Stdio::from(io::stderr()))
		.status()
		.with_context(|| format!("Cannot start {name}. Install Node.js and try again"))?;

	ensure!(status.success(), "{name} failed. Check the messages above");
	Ok(())
}

/// 依存が足りなければインストールする。`RUVO_NO_INSTALL` を指定すると何もしない。
pub fn ensure_installed(root: &Path) -> Result<()> {
	if std::env::var_os("RUVO_NO_INSTALL").is_some() || !missing(root) {
		return Ok(());
	}

	let name = manager(root);

	eprintln!("Installing the dependencies of the app with {name}");
	run(root, name, &["install"])
}

/// アプリの SDK を公開されている最新の版にする。
pub fn upgrade_sdk(root: &Path) -> Result<()> {
	let name = manager(root);
	let add = if name == "npm" { "install" } else { "add" };

	run(root, name, &[add, "ruvo@npm:@ruvodev/core@latest"])
}

/// `x.y.z` の版を数の組にする。
fn number(version: &str) -> Option<[u32; 3]> {
	let mut parts = version.split('.').map(str::parse);
	let number = [
		parts.next()?.ok()?,
		parts.next()?.ok()?,
		parts.next()?.ok()?,
	];

	Some(number)
}

/// CLI を更新した後、`@latest` で依存するアプリの SDK が古ければ入れ直す。
///
/// 通信できなくても、今の SDK のまま続ける。
pub fn update_sdk(root: &Path, source: &Path) {
	if ["RUVO_NO_INSTALL", "RUVO_NO_UPDATE"]
		.iter()
		.any(|name| std::env::var_os(name).is_some())
	{
		return;
	}

	let follows_latest = manifest(root).is_some_and(|package| {
		package["dependencies"]["ruvo"]
			.as_str()
			.is_some_and(|spec| spec.ends_with("@latest"))
	});
	let installed = fs::read_to_string(root.join("node_modules/ruvo/package.json"))
		.ok()
		.and_then(|text| serde_json::from_str::<Value>(&text).ok())
		.and_then(|package| number(package["version"].as_str()?));
	let outdated = installed
		.zip(number(env!("CARGO_PKG_VERSION")))
		.is_some_and(|(installed, cli)| installed < cli);

	if !follows_latest || !outdated {
		return;
	}

	let name = manager(root);
	let update: &[&str] = match name {
		"npm" => &[
			"update",
			"ruvo",
			"--fetch-retries=0",
			"--fetch-timeout=5000",
		],
		"yarn" => &["upgrade", "ruvo"],
		_ => &["update", "ruvo"],
	};

	eprintln!("Updating the ruvo SDK of the app");

	match run(root, name, update) {
		// 次にオフラインでビルドできるように、新しい版が使うクレートも取得する。
		Ok(()) => fetch_crates(source),
		Err(error) => eprintln!("Could not update the SDK: {error:#}"),
	}
}

/// ホストのビルドに使うクレートと Rust を先に取得し、後はオフラインでもビルドできるようにする。
///
/// 失敗しても続ける。足りない分は、オンラインのときのビルドで取得される。
pub fn fetch_crates(source: &Path) {
	if std::env::var_os("RUVO_NO_INSTALL").is_some() {
		return;
	}

	let source = if source.as_os_str().is_empty() {
		sdk_source()
	} else {
		Ok(source.to_owned())
	};
	let Ok(source) = source else {
		return;
	};

	if !source.join("Cargo.lock").is_file() {
		return;
	}

	eprintln!("Downloading what is needed to build offline");

	let fetched = Command::new("cargo")
		.args(["fetch", "--locked"])
		.env("CARGO_NET_RETRY", "0")
		.current_dir(&source)
		.stdout(Stdio::from(io::stderr()))
		.status()
		.is_ok_and(|status| status.success());

	if !fetched {
		eprintln!("Could not download everything. The first build needs a network connection");
	}
}

/// npm 版の本体に Ruvo のソースが渡されていないとき、同じ版を取得して場所を返す。
pub fn sdk_source() -> Result<PathBuf> {
	let version = env!("CARGO_PKG_VERSION");
	let folder = crate::cache::ruvo_home()?.join("sdk").join(version);
	let source = folder.join("node_modules/@ruvodev/source");

	if !source.join("packages/ruvo/src/index.ts").is_file() {
		let package = format!("@ruvodev/source@{version}");

		fs::create_dir_all(&folder)?;
		eprintln!("Downloading the Ruvo SDK {version}");
		run(&folder, "npm", &["install", "--prefix", ".", &package])?;
	}

	Ok(source)
}
