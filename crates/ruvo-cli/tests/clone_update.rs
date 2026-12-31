//! クローン版の SDK を使い、オフラインの自動準備と明示した更新を区別する。
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

/// 依存を解決した後の install だけ失敗させ、手元の SDK が復元されるか調べる。
fn fixture(root: &Path) -> std::io::Result<()> {
	let sdk = root.join("packages/ruvo");
	let version = env!("CARGO_PKG_VERSION");

	fs::create_dir(root.join(".git"))?;
	fs::create_dir_all(sdk.join("src"))?;
	fs::write(sdk.join("src/index.ts"), "// 手元の SDK")?;
	fs::write(
		sdk.join("package.json"),
		format!(r#"{{"version":"{version}"}}"#),
	)?;
	fs::write(root.join("app.ts"), "export default () => null;")?;
	fs::write(root.join("tsconfig.json"), "{}")?;
	fs::write(root.join("package-lock.json"), "{}")?;
	fs::write(
		root.join("package.json"),
		r#"{"ruvoSdk":"cli","dependencies":{"ruvo":"npm:@ruvodev/core@0.0.1"}}"#,
	)?;
	let npm = r#"#!/bin/sh
if [ "$1" = update ]; then exit 0; fi
echo old > node_modules/ruvo/src/index.ts
echo offline >&2
exit 1
"#;

	for (name, body) in [("npm", npm), ("tsc", "#!/bin/sh\nexit 0\n")] {
		let path = root.join(name);

		fs::write(&path, body)?;
		fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
	}

	Ok(())
}

/// テスト用の npm と tsc だけを渡し、本体の更新や利用者の設定を使わない。
fn run(root: &Path, args: &[&str]) -> std::io::Result<Output> {
	Command::new(env!("CARGO_BIN_EXE_ruvo"))
		.env_clear()
		.env("HOME", root)
		.env("PATH", root)
		.env("RUVO_LANG", "en")
		.env("RUVO_SOURCE", root)
		.env("RUVO_NO_UPDATE", "1")
		.current_dir(root)
		.args(["--package-manager", "npm"])
		.args(args)
		.output()
}

/// 同じ失敗でも、検査は手元の SDK を使って続行し、明示した更新だけエラーを返す。
#[test]
fn only_explicit_update_requires_lock_sync() -> std::io::Result<()> {
	let dir = tempfile::tempdir()?;
	let root = dir.path();
	let installed = root.join("node_modules/ruvo/src/index.ts");

	fixture(root)?;

	let auto = run(root, &["inspect", "--entry", "app.ts", "--json"])?;

	assert!(auto.status.success(), "{auto:?}");
	assert!(String::from_utf8_lossy(&auto.stderr).contains("offline"));
	assert_eq!(fs::read_to_string(&installed)?, "// 手元の SDK");

	let explicit = run(root, &["update"])?;
	let error = String::from_utf8_lossy(&explicit.stderr);

	assert_eq!(explicit.status.code(), Some(1), "{explicit:?}");
	assert!(
		error.contains("offline") && error.contains("retry ruvo update"),
		"{error}"
	);
	assert!(explicit.stdout.is_empty());
	assert_eq!(fs::read_to_string(installed)?, "// 手元の SDK");
	Ok(())
}
