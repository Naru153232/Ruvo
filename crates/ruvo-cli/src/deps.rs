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
