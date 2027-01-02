//! `ruvo upgrade`: CLI 本体を新しくする。
//!
//! npm、bun、pnpm、yarn で入れたものは、起動役 (`ruvo.mjs`) が本体を起動する前に更新する。
//! ここでは、クローンから `cargo install` した本体を扱う。

use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::{cache, consolidate, deps};

/// コマンドを実行し、失敗したら中止する。
fn run_in(folder: &Path, program: &str, args: &[&str]) -> Result<()> {
	let status = Command::new(program)
		.args(args)
		.current_dir(folder)
		.status()
		.with_context(|| format!("Cannot start {program}"))?;

	ensure!(
		status.success(),
		"{program} failed. Check the messages above"
	);
	Ok(())
}

/// 符号なしの十進数だけを受け付け、壊れた記録や 32 ビットの上限からは 1 に戻す。
fn record_build(home: &Path) -> u32 {
	let file = home.join("dev-build");
	let number = fs::read_to_string(&file)
		.ok()
		.and_then(|text| {
			let digits = text.trim_matches([' ', '\t', '\r', '\n']);

			digits.bytes().all(|b| b.is_ascii_digit()).then_some(())?;
			digits.parse::<u32>().ok()?.checked_add(1)
		})
		.unwrap_or(1);

	// 番号を残せなくても、入れ直しは続ける。
	let _ = fs::create_dir_all(home).and_then(|()| fs::write(file, number.to_string()));
	number
}

/// 次の開発版の名前。`scripts/lib/dev-version.ts` と共通の試験データで形式を確かめる。
fn dev_version(source: &Path) -> String {
	let number = cache::ruvo_home().map_or(1, |home| record_build(&home));

	match head(source) {
		Some(commit) => format!("dev.{number} {commit}"),
		None => format!("dev.{number}"),
	}
}

/// クローンのソースから本体を入れる。`extra` は cargo への追加の指定。
fn install(source: &Path, dev: &str, extra: &[&str]) -> Result<()> {
	let status = Command::new("cargo")
		.args(["install", "--locked", "--path", "crates/ruvo-cli"])
		.args(extra)
		.env("RUVO_DEV_VERSION", dev)
		.current_dir(source)
		.status()
		.context("Cannot start cargo")?;

	ensure!(status.success(), "cargo failed. Check the messages above");
	Ok(())
}

/// 手動で pull した後や、前回のビルドに失敗した場合も、実行中の本体と比べる。
fn is_current(source: &Path) -> bool {
	let Some(built) = option_env!("RUVO_BUILD_COMMIT") else {
		return false;
	};

	if built.is_empty()
		|| source_version(source).as_deref() != Some(env!("CARGO_PKG_VERSION"))
		|| git_output(source, &["rev-parse", "--verify", "HEAD"]).as_deref() != Some(built)
	{
		return false;
	}

	// Windows は作業ツリーに取り込まないので、追跡先も別に確認する。
	!cfg!(windows)
		|| (git_output(source, &["fetch", "--quiet"]).is_some()
			&& git_output(source, &["rev-parse", "--verify", "@{upstream}"]).as_deref()
				== Some(built))
}

/// クローンしたソースを確認し、実行中の本体と違うときだけ入れ直す。
pub fn run() -> Result<()> {
	ensure!(
		option_env!("RUVO_DISTRIBUTION").is_none(),
		"Update the way you installed it: npm install -g, bun add -g, pnpm add -g or yarn global add, with @ruvodev/cli@latest"
	);

	let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

	ensure!(
		source.join(".git").exists(),
		"The Ruvo source this ruvo was built from is gone. Run cargo uninstall ruvo-cli, then npm install -g @ruvodev/cli"
	);

	if !cfg!(windows) {
		run_in(&source, "git", &["pull", "--ff-only", "--quiet"])?;
	}

	if is_current(&source) {
		println!("ruvo {} is up to date", env!("RUVO_VERSION_TEXT"));
		return Ok(());
	}

	// Windows は実行中のファイルを置き換えられないので、手順を示すだけにする。
	if cfg!(windows) {
		println!(
			"Run these in {}: git pull, then cargo install --locked --path crates/ruvo-cli",
			source.display()
		);
		return Ok(());
	}

	install(&source, &dev_version(&source), &[])?;

	consolidate::run(true);

	Ok(())
}

/// Git が成功したときだけ標準出力を受け取る。
fn git_output(source: &Path, args: &[&str]) -> Option<String> {
	let output = Command::new("git")
		.args(args)
		.current_dir(source)
		.output()
		.ok()
		.filter(|output| output.status.success())?;

	Some(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// 開発版の表示に使う短いコミット ID。分からなければ `None`。
fn head(source: &Path) -> Option<String> {
	git_output(source, &["rev-parse", "--short", "HEAD"])
}

/// クローンの SDK の版。
fn source_version(source: &Path) -> Option<String> {
	let text = fs::read_to_string(source.join("packages/ruvo/package.json")).ok()?;
	let package: Value = serde_json::from_str(&text).ok()?;

	package["version"].as_str().map(str::to_owned)
}

/// `ruvo update` の前に、クローンから入れた本体も新しくする。
///
/// 取り込みで何か変わったか、クローンの版が本体より新しいときだけ入れ直し、新しい本体で
/// 同じコマンドを実行し直して終了する。失敗しても、今の本体で続ける。
/// npm などで入れた本体は、起動役が更新する。
pub fn before_update(source: &Path) {
	let skip = ["CI", "RUVO_NO_UPDATE", "RUVO_NO_INSTALL", "RUVO_SOURCE"]
		.iter()
		.any(|name| env::var_os(name).is_some());

	// Windows は実行中のファイルを置き換えられない。
	if skip || cfg!(windows) || option_env!("RUVO_DISTRIBUTION").is_some() {
		return;
	}

	// 空の場所は、今いるアプリの git を指してしまうので除く。
	if !deps::is_clone(source) {
		return;
	}

	let before = head(source);

	match Command::new("git")
		.args(["pull", "--ff-only", "--quiet"])
		.current_dir(source)
		.output()
	{
		Ok(output) if output.status.success() => {}
		Ok(output) => eprint!("{}", String::from_utf8_lossy(&output.stderr)),
		Err(error) => eprintln!("Cannot start git: {error}"),
	}

	let after = head(source);
	let old = env!("CARGO_PKG_VERSION");
	let new = source_version(source);
	let newer = new
		.as_deref()
		.and_then(deps::number)
		.zip(deps::number(old))
		.is_some_and(|(new, old)| new > old);

	if before == after && !newer {
		return;
	}

	// ビルドは時間がかかるので、変わる版と開発版の番号を先に表示する。
	let dev = dev_version(source);
	let new = new.unwrap_or_else(|| old.to_owned());

	println!("ruvo CLI {} → {new} ({dev})", env!("RUVO_VERSION_TEXT"));

	if let Err(error) = install(source, &dev, &["--quiet"]) {
		eprintln!("Error: {error:#}");
		return;
	}

	let Ok(binary) = env::current_exe() else {
		return;
	};

	if let Ok(status) = Command::new(binary)
		.args(env::args_os().skip(1))
		.env("RUVO_NO_UPDATE", "1")
		.status()
	{
		std::process::exit(status.code().unwrap_or(1));
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// scripts/verify-dev-build.ts と同じ初期値で、読み取りと書き戻しを確認する。
	#[test]
	fn records_the_same_build_as_the_installer() -> Result<()> {
		let data = include_str!("../tests/fixtures/dev-version.json");
		let cases: Vec<(Option<String>, u32)> = serde_json::from_str(data)?;
		let home = tempfile::tempdir()?;
		let file = home.path().join("dev-build");

		for (previous, expected) in cases {
			if let Some(value) = &previous {
				fs::write(&file, value)?;
			} else if file.exists() {
				fs::remove_file(&file)?;
			}

			assert_eq!(record_build(home.path()), expected, "{previous:?}");
			assert_eq!(fs::read_to_string(&file)?, expected.to_string());
		}

		assert_eq!(record_build(&file), 1);
		Ok(())
	}
}
