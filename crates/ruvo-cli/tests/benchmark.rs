//! 計測時の再変換にも、型検査時と同じ公開設定を渡す。アプリの起動や外部通信は行わない。
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

/// 名前付きと直接の参照を組み合わせ、実測中にディスクキャッシュを参照しないことも調べる。
#[test]
fn benchmark_uses_the_checked_public_values() -> anyhow::Result<()> {
	let dir = tempfile::tempdir()?;
	let root = dir.path();
	let tsc = root.join("tsc");

	fs::create_dir(root.join("src"))?;
	fs::write(&tsc, "#!/bin/sh\nexit 0\n")?;
	fs::set_permissions(&tsc, fs::Permissions::from_mode(0o755))?;
	fs::write(root.join("tsconfig.json"), "{}")?;
	fs::write(
		root.join("ruvo.config.ts"),
		r#"export default { publicEnv: ["RUVO_PUBLIC_TITLE"], secretEnv: ["LEGACY_LABEL"] };"#,
	)?;
	fs::write(root.join(".env"), "RUVO_PUBLIC_TITLE=Sample title\n")?;
	fs::write(root.join(".env.local"), "invalid line\n")?;
	fs::write(root.join("src/part.ts"), "export const space = ' ';")?;
	fs::write(
		root.join("src/app.ts"),
		r#"import { LEGACY_LABEL as label } from "ruvo/env";
		import { space } from "./part";
		export default () => import.meta.env.RUVO_PUBLIC_TITLE + space + label;"#,
	)?;

	let result = Command::new(env!("CARGO_BIN_EXE_ruvo"))
		.env_clear()
		.env("PATH", root)
		.env("HOME", root)
		.env("RUVO_SOURCE", root)
		.env("RUVO_NO_INSTALL", "1")
		.env("RUVO_NO_UPDATE", "1")
		.env("RUVO_LANG", "en")
		.env("LEGACY_LABEL", "Sample label")
		.current_dir(root)
		.args([
			"benchmark",
			"--entry",
			"src/app.ts",
			"--iterations",
			"1",
			"--json",
		])
		.output()?;
	let diagnostics = String::from_utf8_lossy(&result.stderr);

	assert!(result.status.success(), "{diagnostics}");
	assert_eq!(diagnostics.matches("LEGACY_LABEL").count(), 1);
	let reports: serde_json::Value = serde_json::from_slice(&result.stdout)?;

	assert_eq!(reports[0]["name"], "full");
	assert_eq!(reports[1]["name"], "entry-unchanged");
	assert!(!root.join(".ruvo/cache/compiler").exists());
	Ok(())
}
