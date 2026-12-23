//! `velix setup` と `velix dev` を実際に動かす。エンジンは代役。
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn write(root: &Path, path: &str, body: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

/// 依存のない小さなワークスペース。shell は代役の実行ファイルに置き換わるだけ。
fn fake_source(dir: &Path) {
    write(
        dir,
        "Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\"]\n",
    );
    for name in ["velix-engine", "velix-shell-headless"] {
        write(
            dir,
            &format!("crates/{name}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"),
        );
    }
    write(dir, "crates/velix-engine/src/lib.rs", "");
    write(
        dir,
        "crates/velix-shell-headless/src/main.rs",
        r#"use std::os::unix::process::CommandExt;
fn main() {
    let error = std::process::Command::new(std::env::var("VELIX_FAKE_SHELL").unwrap()).exec();
    panic!("{error}");
}
"#,
    );
}

fn velix(source: &Path, home: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_velix"));
    command.env("VELIX_HOME", home).env("VELIX_SOURCE", source);
    command
}

fn fake_shell() -> PathBuf {
    let bin = Path::new(env!("CARGO_BIN_EXE_velix"));
    bin.parent().unwrap().join("examples/fake_shell")
}

struct Kill(Child);
impl Drop for Kill {
    fn drop(&mut self) {
        // SIGTERM なら velix がアプリも終了させる。
        let _ = Command::new("kill").arg(self.0.id().to_string()).status();
        let _ = self.0.wait();
    }
}

fn wait_line(log: &Path, what: impl Fn(&str) -> bool) -> String {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(10) {
        let text = fs::read_to_string(log).unwrap_or_default();
        // 書き込み途中の行は見ない。
        let complete = &text[..text.rfind('\n').map_or(0, |i| i + 1)];
        if let Some(line) = complete.lines().find(|l| what(l)) {
            return line.to_string();
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!(
        "届きません: {}",
        fs::read_to_string(log).unwrap_or_default()
    );
}

#[test]
fn setup_then_dev_sends_only_changes_without_cargo() {
    let dir = tempfile::tempdir().unwrap();
    let (source, home, app) = (
        dir.path().join("source"),
        dir.path().join("home"),
        dir.path().join("app"),
    );
    fake_source(&source);
    write(&app, "src/App.tsx", "one");
    write(&app, "src/app.css", "a {}");

    let early = velix(&source, &home)
        .args(["dev", "headless", "--root"])
        .arg(&app)
        .output()
        .unwrap();
    assert!(!early.status.success());
    assert!(String::from_utf8_lossy(&early.stderr).contains("velix setup headless"));

    let setup = || {
        velix(&source, &home)
            .args(["setup", "headless"])
            .output()
            .unwrap()
    };
    let first = setup();
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert!(String::from_utf8_lossy(&first.stdout).contains("保存しました"));
    assert!(String::from_utf8_lossy(&setup().stdout).contains("準備済み"));

    // dev 中に cargo が呼ばれたら分かるようにする。
    let marker = dir.path().join("cargo-was-called");
    let shim = dir.path().join("shim/cargo");
    write(
        dir.path(),
        "shim/cargo",
        &format!("#!/bin/sh\ntouch {}\nexit 1\n", marker.display()),
    );
    fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        shim.parent().unwrap().display(),
        std::env::var("PATH").unwrap()
    );

    let log = dir.path().join("log");
    let _dev = Kill(
        velix(&source, &home)
            .args(["dev", "headless", "--root"])
            .arg(&app)
            .env("PATH", path)
            .env("VELIX_FAKE_SHELL", fake_shell())
            .env("VELIX_FAKE_LOG", &log)
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let full = wait_line(&log, |l| l.contains("\"rev\":1"));
    assert!(
        full.contains("src/App.tsx") && full.contains("src/app.css"),
        "{full}"
    );
    assert!(wait_line(&log, |l| l.starts_with("second ")).contains("src/App.tsx"));
    assert_eq!(
        wait_line(&log, |l| l.starts_with("rejected")),
        "rejected true"
    );

    let saved = Instant::now();
    write(&app, "src/app.css", "b {}");
    let delta = wait_line(&log, |l| l.starts_with('{') && l.contains("\"rev\":2"));
    println!("保存から受信まで {:?}", saved.elapsed());
    assert!(
        delta.contains("b {}") && !delta.contains("App.tsx\",\"code"),
        "{delta}"
    );

    fs::remove_file(app.join("src/app.css")).unwrap();
    let removed = wait_line(&log, |l| l.starts_with('{') && l.contains("\"rev\":3"));
    assert!(
        removed.contains("\"removed\":[\"src/app.css\"]"),
        "{removed}"
    );
    assert!(!marker.exists(), "dev が cargo を呼びました");
}

#[test]
fn unsupported_platforms_say_so() {
    let dir = tempfile::tempdir().unwrap();
    fake_source(dir.path());
    for platform in ["ios", "android", "web", "windows", "linux"] {
        let out = velix(dir.path(), dir.path())
            .args(["dev", platform])
            .output()
            .unwrap();
        assert!(!out.status.success());
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("まだ対応していません"),
            "{platform}"
        );
    }
}
