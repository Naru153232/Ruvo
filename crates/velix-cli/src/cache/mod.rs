//! エンジンの事前コンパイル結果を保存するキャッシュ。
//!
//! 保存先は `$VELIX_HOME/engines/<platform>/<key>/`。key はエンジンのソース、Cargo.lock、
//! rustc のバージョン、target、profile のハッシュなので、どれかが変われば別の場所になる。

mod build;
mod guard;
mod integrity;
mod key;
mod list;
mod maintenance;
mod prune;
#[cfg(test)]
mod tests;
mod usage;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};

use crate::platform::Driver;

pub use build::{Build, Optimization};
pub(crate) use guard::active;
pub(crate) use integrity::fingerprint;
pub use key::{Toolchain, engine_key};
pub(super) use list::list;
pub(crate) use maintenance::Options;

pub const PROFILE: &str = "release";

/// キャッシュの置き場所。
pub fn velix_home() -> Result<PathBuf> {
	if let Some(dir) = std::env::var_os("VELIX_HOME").filter(|v| !v.is_empty()) {
		return std::path::absolute(dir).context("VELIX_HOME を解決できません");
	}

	let home = std::env::var_os("HOME")
		.or_else(|| std::env::var_os("USERPROFILE"))
		.context("ホームディレクトリが分かりません。VELIX_HOME を指定してください")?;

	Ok(PathBuf::from(home).join(".velix"))
}

/// 1つのキャッシュのディレクトリ。
fn entry_dir(home: &Path, build: &Build, key: &str) -> PathBuf {
	home.join("engines").join(build.platform).join(key)
}

/// 完成しているキャッシュがあれば、成果物のパスを返す。
/// 成果物は実行ファイルでも、.app のようなディレクトリでもよい。
pub fn lookup(home: &Path, build: &Build, key: &str) -> Option<PathBuf> {
	let base = home.join("engines");
	let dir = entry_dir(home, build, key);

	if !guard::directory(&base).ok()?
		|| !guard::directory(&base.join(build.platform)).ok()?
		|| !guard::directory(&dir).ok()?
	{
		return None;
	}

	let item = list::Manifest::read(&dir, true).ok()?;

	if item.target != build.target
		|| (build.optimize.is_some() && item.features.as_deref() != Some(&build.cargo_features()))
		|| item
			.optimize
			.as_deref()
			.is_some_and(|name| Some(name) != build.optimize.map(Optimization::name))
	{
		return None;
	}

	integrity::child(&dir, &item.artifact)
}

/// ファイルかディレクトリをコピーする。
pub(crate) fn copy_artifact(from: &Path, to: &Path) -> Result<()> {
	let meta = from.symlink_metadata()?;

	if !meta.is_dir() && !meta.is_file() {
		bail!(
			"リンクや特殊ファイルはキャッシュできません: {}",
			from.display()
		);
	}

	if meta.is_dir() {
		fs::create_dir(to)?;

		for entry in fs::read_dir(from)? {
			let entry = entry?;

			copy_artifact(&entry.path(), &to.join(entry.file_name()))?;
		}
	} else {
		fs::copy(from, to).with_context(|| format!("{} をコピーできません", from.display()))?;
	}

	Ok(())
}

/// 成果物をキャッシュに入れる。一時ディレクトリを作ってから rename するので、
/// 途中で失敗しても壊れたキャッシュは使われない。
pub fn store(
	home: &Path,
	build: &Build,
	key: &str,
	built: &Path,
	toolchain: &Toolchain,
) -> Result<PathBuf> {
	let base = home.join("engines");

	fs::create_dir_all(&base)?;
	ensure!(guard::directory(&base)?, "保存先がありません");
	let parent = base.join(build.platform);

	fs::create_dir_all(&parent)?;
	ensure!(guard::directory(&parent)?, "保存先がありません");
	let staging = tempfile::Builder::new()
		.prefix(".tmp-")
		.tempdir_in(&parent)?;
	let tmp = staging.path();

	let name = built
		.file_name()
		.and_then(|n| n.to_str())
		.context("成果物の名前が不正です")?;

	copy_artifact(built, &tmp.join(name))?;
	let (size, digest) = integrity::fingerprint(&tmp.join(name))?;
	let manifest = serde_json::json!({
		"artifact": name,
		"size": size,
		"sha256": digest,
		"target": build.target,
		"profile": PROFILE,
		"features": build.cargo_features(),
		"optimize": build.optimize.map(Optimization::name),
		"rustc": toolchain.version.lines().next(),
	});

	fs::write(
		tmp.join("manifest.json"),
		serde_json::to_vec_pretty(&manifest)?,
	)?;

	if let Some(existing) = lookup(home, build, key) {
		return Ok(existing); // 同時に走った別の setup が先に終わった。
	}

	let dir = entry_dir(home, build, key);

	clear_incomplete(&dir, name)?;

	if let Err(err) = fs::rename(tmp, &dir)
		&& lookup(home, build, key).is_none()
	{
		return Err(err).context("キャッシュを保存できません");
	}

	Ok(dir.join(name))
}

/// 修復に必要な世代だけを外す。リンクやホスト以外のファイルがあれば中止する。
fn clear_incomplete(dir: &Path, name: &str) -> Result<()> {
	if guard::directory(dir)? {
		// 破損の復旧でも、利用者が直下に置いた他のファイルを巻き込まない。
		for entry in fs::read_dir(dir)? {
			let entry = entry?;
			let file = entry.file_name();
			let kind = entry.file_type()?;

			ensure!(
				(file == name && (kind.is_dir() || kind.is_file()))
					|| (file == "manifest.json" && kind.is_file()),
				"保存先に管理外のファイルがあります"
			);
		}

		fs::remove_dir_all(dir)?;
	}

	Ok(())
}

/// 準備の結果。
pub enum Setup {
	Cached(PathBuf),
	Built(PathBuf),
}

/// キャッシュがなければエンジンをビルドして保存する。
pub fn setup(
	home: &Path,
	source: &Path,
	toolchain: &Toolchain,
	driver: &dyn Driver,
) -> Result<Setup> {
	prepare(home, source, toolchain, driver, None)
}

/// 開発用と配布用の生成物は別の出力先に置き、異なる feature の混入を防ぐ。
pub fn prepare(
	home: &Path,
	source: &Path,
	toolchain: &Toolchain,
	driver: &dyn Driver,
	package: Option<(Optimization, velix_compiler::NativeFeatures)>,
) -> Result<Setup> {
	let mut build = driver.build(toolchain)?;

	if let Some((mode, features)) = package {
		build.configure(mode, features);
	}

	if !source.join("Cargo.lock").is_file() {
		cargo(source, &["generate-lockfile"], &[])?;
	}

	let key = engine_key(source, toolchain, &build)?;

	if let Some(artifact) = lookup(home, &build, &key) {
		return Ok(Setup::Cached(artifact));
	}

	// target は key をまたいで共有し、2回目以降の setup を差分ビルドにする。
	let target_dir = match build.optimize {
		Some(mode) => home.join(format!("build-{}", mode.name())),
		None => home.join("build"),
	};

	fs::create_dir_all(&target_dir)?;
	// 同じ出力先への並行ビルドでは、cargo 終了後の収集と署名も直列にする。
	let lock = fs::File::options()
		.create(true)
		.truncate(false)
		.read(true)
		.write(true)
		.open(target_dir.join(format!(".{}.lock", build.platform)))?;

	lock.lock()?;

	if let Some(artifact) = lookup(home, &build, &key) {
		return Ok(Setup::Cached(artifact));
	}

	cargo_build(source, &build, &target_dir)?;
	let release = target_dir.join(&build.target).join(PROFILE);
	let built = if build.optimize.is_some() {
		driver.collect_packaged(source, &release, build.features)?
	} else {
		driver.collect(source, &release)?
	};

	// ビルド中のソース変更を、新しいソースから作った成果物として登録しない。
	if engine_key(source, toolchain, &build)? != key {
		bail!("ビルド中に Velix のソースが変わりました。もう一度実行してください");
	}

	Ok(Setup::Built(store(home, &build, &key, &built, toolchain)?))
}

/// プラットフォームのパッケージを release でビルドする。
fn cargo_build(source: &Path, build: &Build, target_dir: &Path) -> Result<()> {
	let target_dir = target_dir
		.to_str()
		.context("VELIX_HOME が UTF-8 ではありません")?;
	let mut args = vec!["build", "--release", "--locked", "--package", build.package];

	args.extend(["--target", &build.target, "--target-dir", target_dir]);
	let features = build.cargo_features();

	if build.optimize.is_some() {
		args.extend(["--no-default-features", "--features", &features]);
	}

	let mut env = build.env.clone();
	let config;

	if build.optimize.is_some() {
		// 生成コードの場所も残さない。ソースなどの指定が重なる場合は後者を優先する。
		let mut remaps = vec![key::remap(Path::new(target_dir), "/velix-target")];

		remaps.extend(key::path_remaps(source));

		if let Some(mut flags) = user_rustflags() {
			// 環境変数の指定があると設定は読まれないので、利用者の指定の後ろに足す。
			flags.extend(remaps);
			env.push(("CARGO_ENCODED_RUSTFLAGS".into(), flags.join("\x1f").into()));
		} else {
			// 対象ごとの設定は配列を結合するため、既存の指定を上書きしない。
			config = format!(
				"target.{}.rustflags={}",
				build.target,
				serde_json::to_string(&remaps)?
			);
			args.extend(["--config", &config]);
		}
	}

	cargo(source, &args, &env)
}

/// Cargo と同じ優先順で、環境変数に指定されたコンパイル引数を読む。
fn user_rustflags() -> Option<Vec<String>> {
	if let Ok(encoded) = std::env::var("CARGO_ENCODED_RUSTFLAGS") {
		return Some(
			encoded
				.split('\x1f')
				.filter(|flag| !flag.is_empty())
				.map(str::to_string)
				.collect(),
		);
	}

	std::env::var("RUSTFLAGS")
		.ok()
		.map(|flags| flags.split_whitespace().map(str::to_string).collect())
}

/// ソースの場所で cargo を実行する。
fn cargo(source: &Path, args: &[&str], env: &[(String, std::ffi::OsString)]) -> Result<()> {
	let status = Command::new("cargo")
		.args(args)
		.envs(env.iter().map(|(k, v)| (k, v)))
		.current_dir(source)
		.status()
		.context("cargo を実行できません")?;

	if !status.success() {
		bail!("cargo {} が失敗しました", args[0]);
	}

	Ok(())
}
