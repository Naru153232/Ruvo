//! エンジンの事前コンパイル結果を保存するキャッシュ。
//!
//! 保存先は `$VELIX_HOME/engines/<key>/`。key はエンジンのソース、Cargo.lock、
//! rustc のバージョン、target、profile のハッシュなので、どれかが変われば別の場所になる。

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};

pub const PROFILE: &str = "release";
const ENGINE_CRATE: &str = "velix-engine";
/// エンジンに含まれないクレート。ここを変えてもエンジンは作り直さない。
/// それ以外の `crates/*` は、あとから増えてもハッシュに含める。
const NON_ENGINE_CRATES: [&str; 2] = ["velix-cli", "velix-compiler"];

pub fn velix_home() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("VELIX_HOME").filter(|v| !v.is_empty()) {
        return std::path::absolute(dir).context("VELIX_HOME を解決できません");
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .context("ホームディレクトリが分かりません。VELIX_HOME を指定してください")?;
    Ok(PathBuf::from(home).join(".velix"))
}

#[derive(Debug, Clone)]
pub struct Toolchain {
    /// `rustc -Vv` の出力全体。
    pub version: String,
    pub target: String,
}

impl Toolchain {
    /// `source` の rust-toolchain 指定が効くように、その場所で rustc を呼ぶ。
    pub fn detect(source: &Path) -> Result<Self> {
        let out = Command::new("rustc")
            .arg("-Vv")
            .current_dir(source)
            .output()
            .context("rustc を実行できません。Rust をインストールしてください")?;
        if !out.status.success() {
            bail!(
                "rustc -Vv が失敗しました: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
        let version = String::from_utf8(out.stdout)?;
        let target = version
            .lines()
            .find_map(|l| l.strip_prefix("host: "))
            .context("rustc -Vv に host がありません")?
            .to_string();
        Ok(Self { version, target })
    }
}

/// キャッシュキーを作る。ビルドは一切しない。
pub fn engine_key(source: &Path, toolchain: &Toolchain, build: &Build) -> Result<String> {
    if !source.join("crates").join(ENGINE_CRATE).is_dir() {
        bail!(
            "{} に crates/{ENGINE_CRATE} がありません。--source か VELIX_SOURCE で Velix のソースを指定してください",
            source.display()
        );
    }
    let mut files = BTreeMap::new();
    for name in [
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain",
        "rust-toolchain.toml",
        ".cargo/config.toml",
    ] {
        let path = source.join(name);
        if path.is_file() {
            files.insert(name.to_string(), path);
        }
    }
    for entry in fs::read_dir(source.join("crates"))? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type()?.is_dir() && !NON_ENGINE_CRATES.contains(&name.as_str()) {
            collect(&entry.path(), &format!("crates/{name}"), &mut files)?;
        }
    }

    let mut hash = Sha256::new();
    // 長さを先に書いて、区切りがずれた別の入力が同じハッシュにならないようにする。
    let mut feed = |data: &[u8]| {
        hash.update((data.len() as u64).to_le_bytes());
        hash.update(data);
    };
    feed(toolchain.version.as_bytes());
    feed(build.target.as_bytes());
    feed(build.package.as_bytes());
    feed(PROFILE.as_bytes());
    for (name, path) in files {
        feed(name.as_bytes());
        feed(&fs::read(&path).with_context(|| format!("{} を読めません", path.display()))?);
    }
    Ok(hash
        .finalize()
        .iter()
        .take(16)
        .map(|b| format!("{b:02x}"))
        .collect())
}

fn collect(dir: &Path, prefix: &str, files: &mut BTreeMap<String, PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "target" || name.starts_with('.') || name.ends_with('~') {
            continue;
        }
        let rel = format!("{prefix}/{name}");
        if entry.file_type()?.is_dir() {
            collect(&entry.path(), &rel, files)?;
        } else {
            files.insert(rel, entry.path());
        }
    }
    Ok(())
}

/// 何を作るか。プラットフォームごとに異なる。
#[derive(Debug, Clone)]
pub struct Build {
    /// キャッシュを分ける名前。
    pub platform: &'static str,
    pub package: &'static str,
    pub target: String,
}

fn entry_dir(home: &Path, build: &Build, key: &str) -> PathBuf {
    home.join("engines").join(build.platform).join(key)
}

/// 完成しているキャッシュがあれば、成果物のパスを返す。
/// 成果物は実行ファイルでも、.app のようなディレクトリでもよい。
pub fn lookup(home: &Path, build: &Build, key: &str) -> Option<PathBuf> {
    let dir = entry_dir(home, build, key);
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("manifest.json")).ok()?).ok()?;
    let artifact = dir.join(manifest["artifact"].as_str()?);
    (manifest["size"].as_u64() == Some(total_size(&artifact).ok()?)).then_some(artifact)
}

fn total_size(path: &Path) -> std::io::Result<u64> {
    let meta = path.metadata()?;
    if !meta.is_dir() {
        return Ok(meta.len());
    }
    fs::read_dir(path)?.try_fold(0, |sum, e| Ok(sum + total_size(&e?.path())?))
}

fn copy_artifact(from: &Path, to: &Path) -> Result<()> {
    if from.is_dir() {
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
        let manifest = serde_json::json!({
            "artifact": name,
            "size": total_size(&tmp.join(name))?,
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

pub enum Setup {
    Cached(PathBuf),
    Built(PathBuf),
}

/// キャッシュがなければエンジンをビルドして保存する。
pub fn setup(home: &Path, source: &Path, toolchain: &Toolchain, build: &Build) -> Result<Setup> {
    if !source.join("Cargo.lock").is_file() {
        cargo(source, &["generate-lockfile"])?;
    }
    let key = engine_key(source, toolchain, build)?;
    if let Some(artifact) = lookup(home, build, &key) {
        return Ok(Setup::Cached(artifact));
    }

    // target は key をまたいで共有し、2回目以降の setup を差分ビルドにする。
    let target_dir = home.join("build");
    let target_dir_arg = target_dir
        .to_str()
        .context("VELIX_HOME が UTF-8 ではありません")?;
    cargo(
        source,
        &[
            "build",
            "--release",
            "--package",
            build.package,
            "--target",
            &build.target,
            "--target-dir",
            target_dir_arg,
        ],
    )?;
    let built = target_dir.join(&build.target).join(PROFILE).join(format!(
        "{}{}",
        build.package,
        std::env::consts::EXE_SUFFIX
    ));

    // cargo が Cargo.lock を更新した場合に備えて、ビルド後の内容で key を作り直す。
    let key = engine_key(source, toolchain, build)?;
    Ok(Setup::Built(store(home, build, &key, &built, toolchain)?))
}

fn cargo(source: &Path, args: &[&str]) -> Result<()> {
    let status = Command::new("cargo")
        .args(args)
        .current_dir(source)
        .status()
        .context("cargo を実行できません")?;
    if !status.success() {
        bail!("cargo {} が失敗しました", args[0]);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (path, body) in [
            ("Cargo.toml", "[workspace]"),
            ("Cargo.lock", "lock"),
            ("crates/velix-engine/src/main.rs", "fn main() {}"),
            ("crates/velix-protocol/src/lib.rs", ""),
            ("crates/velix-cli/src/main.rs", "fn main() {}"),
        ] {
            write(dir.path(), path, body);
        }
        dir
    }

    fn write(root: &Path, path: &str, body: &str) {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }

    fn toolchain() -> Toolchain {
        Toolchain {
            version: "rustc 1".into(),
            target: "t".into(),
        }
    }

    fn build() -> Build {
        Build {
            platform: "headless",
            package: "velix-shell-headless",
            target: "t".into(),
        }
    }

    #[test]
    fn key_changes_only_with_engine_inputs() {
        let dir = source();
        let key = || engine_key(dir.path(), &toolchain(), &build()).unwrap();
        let first = key();

        write(dir.path(), "crates/velix-cli/src/main.rs", "changed");
        write(dir.path(), "crates/velix-engine/target/junk", "x");
        write(dir.path(), "README.md", "x");
        assert_eq!(key(), first);

        for path in [
            "Cargo.lock",
            "crates/velix-protocol/src/lib.rs",
            "crates/velix-render/src/lib.rs",
        ] {
            let before = key();
            write(dir.path(), path, "changed");
            assert_ne!(key(), before, "{path}");
        }

        let other = Toolchain {
            version: "rustc 2".into(),
            target: "t".into(),
        };
        assert_ne!(engine_key(dir.path(), &other, &build()).unwrap(), key());
        let macos = Build {
            package: "velix-shell-macos",
            ..build()
        };
        assert_ne!(engine_key(dir.path(), &toolchain(), &macos).unwrap(), key());
    }

    #[test]
    fn incomplete_cache_is_not_used() {
        let home = tempfile::tempdir().unwrap();
        let (h, b, t) = (home.path(), build(), toolchain());
        let built = h.join("built");
        fs::write(&built, "binary").unwrap();

        assert!(store(h, &b, "k", &h.join("missing"), &t).is_err());
        assert!(lookup(h, &b, "k").is_none());

        let cached = store(h, &b, "k", &built, &t).unwrap();
        assert_eq!(lookup(h, &b, "k"), Some(cached.clone()));

        fs::write(&cached, "bin").unwrap(); // 途中で切れた実行ファイル
        assert!(lookup(h, &b, "k").is_none());
        store(h, &b, "k", &built, &t).unwrap();
        assert!(lookup(h, &b, "k").is_some());
    }

    #[test]
    fn directory_artifacts_are_cached() {
        let home = tempfile::tempdir().unwrap();
        let app = home.path().join("Velix.app");
        write(&app, "Contents/MacOS/velix", "binary");
        let cached = store(home.path(), &build(), "k", &app, &toolchain()).unwrap();
        assert!(cached.join("Contents/MacOS/velix").is_file());
        assert_eq!(lookup(home.path(), &build(), "k"), Some(cached));
    }
}
