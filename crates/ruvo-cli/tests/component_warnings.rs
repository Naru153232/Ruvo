//! 対象 OS の変更、型エラー、JSON 出力を、実際の TypeScript と SDK で検証する。

use std::fs;
use std::path::Path;
use std::process::Command;

/// 通常の警告は成功、存在しない名前は型エラーのまま。標準出力はどちらも JSON 一つに保つ。
#[test]
#[ignore = "Node.js と packages/ruvo の開発依存が必要"]
fn check_and_lint_suggest_alternatives_without_changing_json_status() {
	let tmp = tempfile::tempdir().unwrap();
	let root = tmp.path();
	let sdk = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/ruvo");
	let config = include_str!("../../../examples/counter/tsconfig.json").replace(
		"../../packages/ruvo",
		&sdk.to_string_lossy().replace('\\', "/"),
	);
	let app = root.join("src/App.tsx");
	let settings = root.join("ruvo.config.ts");

	fs::create_dir(root.join("src")).unwrap();
	fs::write(root.join("tsconfig.json"), config).unwrap();
	fs::write(&settings, "export default { platforms: ['web'] };").unwrap();
	fs::write(
		&app,
		r#"import { GlassPanel as Panel, SymbolView } from "ruvo";
import { NativeBottomTab as Legacy, NativeBottomTabs as OldBar } from "ruvo/native-tabs";
export default function App() {
	return <Panel><Legacy.View /><SymbolView name="house" />
		<SymbolView name="house" fallback="Home" /><OldBar items={[]} /></Panel>;
}"#,
	)
	.unwrap();
	let run = |command: &str, lang: &str, expected: bool| {
		let output = Command::new(env!("CARGO_BIN_EXE_ruvo"))
			.current_dir(root)
			.env_remove("RUVO_SOURCE")
			.env("RUVO_LANG", lang)
			.env("RUVO_NO_UPDATE", "1")
			.env("RUVO_NO_INSTALL", "1")
			.args([command, "--json"])
			.output()
			.unwrap();
		let text = String::from_utf8_lossy(&output.stderr).into_owned();
		let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();

		assert_eq!(output.status.success(), expected, "{text}");
		assert_eq!(json["command"], command);
		assert_eq!(json["ok"], expected);
		assert_eq!(json["diagnostics"].as_array().unwrap().is_empty(), expected);
		assert!(!json.to_string().contains("RUVO-UI-"));
		text
	};
	let first = run("check", "ja", true);

	assert!(
		first.contains("警告 src/App.tsx:4:10 RUVO-UI-001 GlassPanel は非推奨"),
		"{first}"
	);
	assert!(
		first.contains("BottomTab.View") && first.contains("appearance: \"glass\""),
		"{first}"
	);
	assert!(
		first.contains("NativeBottomTabs は非推奨")
			&& first.contains("ruvo/bottom-tabs, appearance=\"glass\""),
		"{first}"
	);
	assert_eq!(first.matches("RUVO-UI-002").count(), 1, "{first}");
	assert!(first.contains("SymbolView は web で使えません"), "{first}");
	assert_eq!(run("check", "ja", true), first);

	// ソースのキャッシュを変えずに対象 OS だけを変える。
	fs::write(&settings, "export default { platforms: ['ios'] };").unwrap();
	let supported = run("lint", "en", true);

	assert!(!supported.contains("RUVO-UI-002"), "{supported}");
	assert!(supported.contains("GlassView + Text"), "{supported}");
	fs::write(
		&app,
		r#"import { WebView as Browser, TextInput, Buton } from "ruvo";
export default () => <><Browser/><TextInput/><Buton/></>;"#,
	)
	.unwrap();
	let failed = run("check", "en", false);

	assert!(
		failed.contains("RUVO-UI-003 WebView") && failed.contains("ruvo/web-view"),
		"{failed}"
	);
	assert!(
		failed.contains("Try Input") && failed.contains("TS2305"),
		"{failed}"
	);
	assert!(
		failed.contains("Button") && failed.contains("TS2724"),
		"{failed}"
	);
}
