//! エンジンの事前コンパイル結果を保存するキャッシュ。
//!
//! 保存先は `$VELIX_HOME/engines/<platform>/<key>/`。key はエンジンのソース、Cargo.lock、
//! rustc のバージョン、target、profile のハッシュなので、どれかが変われば別の場所になる。

mod integrity;
mod key;
mod list;
#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::platform::Driver;

pub(crate) use integrity::fingerprint;
pub use key::{Toolchain, engine_key};
pub use list::list;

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

/// 配布用 Rust バイナリの最適化。標準は Cargo の release 設定。
#[derive(Debug, Clone, Copy, clap::ValueEnum, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Optimization {
	Balanced,
	Size,
	Speed,
}

impl Optimization {
	/// 生成物とキャッシュの区別に使う安定した名前。
	fn name(self) -> &'static str {
		match self {
			Self::Balanced => "balanced",
			Self::Size => "size",
			Self::Speed => "speed",
		}
	}
}

/// 何を作るか。プラットフォームごとに異なる。
#[derive(Debug, Clone)]
pub struct Build {
	/// None のときだけ、開発接続を含める。
	pub optimize: Option<Optimization>,
	/// キャッシュを分ける名前。
	pub platform: &'static str,
	pub package: &'static str,
	pub target: String,
	/// cargo に渡す環境変数。キーにも含めるので、結果を変える値はここに置く。
	pub env: Vec<(String, std::ffi::OsString)>,
}

/// 1つのキャッシュのディレクトリ。
fn entry_dir(home: &Path, build: &Build, key: &str) -> PathBuf {
	home.join("engines").join(build.platform).join(key)
}

/// 完成しているキャッシュがあれば、成果物のパスを返す。
/// 成果物は実行ファイルでも、.app のようなディレクトリでもよい。
pub fn lookup(home: &Path, build: &Build, key: &str) -> Option<PathBuf> {
	let dir = entry_dir(home, build, key);
	let manifest: serde_json::Value =
		serde_json::from_slice(&fs::read(dir.join("manifest.json")).ok()?).ok()?;
	let artifact = integrity::child(&dir, manifest["artifact"].as_str()?)?;
	let (size, digest) = integrity::fingerprint(&artifact).ok()?;
	(manifest["size"].as_u64() == Some(size)
		&& manifest["sha256"] == digest
		&& manifest["target"] == build.target
		&& manifest["profile"] == PROFILE)
		.then_some(artifact)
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
	let parent = home.join("engines").join(build.platform);
	fs::create_dir_all(&parent)?;
	let tmp = parent.join(format!(".tmp-{key}-{}", std::process::id()));
	let _ = fs::remove_dir_all(&tmp);
	fs::create_dir(&tmp)?;

	let result = (|| {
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
		if dir.exists() {
			fs::remove_dir_all(&dir)?;
		}
		if let Err(err) = fs::rename(&tmp, &dir)
			&& lookup(home, build, key).is_none()
		{
			return Err(err).context("キャッシュを保存できません");
		}
		Ok(dir.join(name))
	})();
	let _ = fs::remove_dir_all(&tmp);
	result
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
	optimize: Option<Optimization>,
) -> Result<Setup> {
	let mut build = driver.build(toolchain)?;
	build.optimize = optimize;
	if let Some(mode) = optimize {
		let strip = if matches!(mode, Optimization::Size) {
			"symbols"
		} else {
			"debuginfo"
		};
		build
			.env
			.push(("CARGO_PROFILE_RELEASE_STRIP".into(), strip.into()));
		match mode {
			Optimization::Size => {
				build
					.env
					.push(("CARGO_PROFILE_RELEASE_OPT_LEVEL".into(), "z".into()));
				build
					.env
					.push(("CARGO_PROFILE_RELEASE_LTO".into(), "fat".into()));
				build
					.env
					.push(("CARGO_PROFILE_RELEASE_CODEGEN_UNITS".into(), "1".into()));
			}
			Optimization::Speed => {
				build
					.env
					.push(("CARGO_PROFILE_RELEASE_OPT_LEVEL".into(), "3".into()));
				build
					.env
					.push(("CARGO_PROFILE_RELEASE_LTO".into(), "thin".into()));
			}
			Optimization::Balanced => (),
		}
	}
	if !source.join("Cargo.lock").is_file() {
		cargo(source, &["generate-lockfile"], &[])?;
	}
	let key = engine_key(source, toolchain, &build)?;
	if let Some(artifact) = lookup(home, &build, &key) {
		return Ok(Setup::Cached(artifact));
	}

	// target は key をまたいで共有し、2回目以降の setup を差分ビルドにする。
	let target_dir = match optimize {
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
	let built = if optimize.is_some() {
		driver.collect_packaged(source, &release)?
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
	if build.optimize.is_some() {
		args.extend(["--no-default-features", "--features", "packaged"]);
	}
	cargo(source, &args, &build.env)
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
