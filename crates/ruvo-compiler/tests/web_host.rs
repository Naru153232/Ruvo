//! Web ホストを一つにまとめても、名前の解決や初期化の順序が変わらないことを確かめる。

use std::collections::BTreeMap;

use ruvo_compiler::compact_web_host;

/// 小さなホストの入力を作る。
fn files(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
	entries
		.iter()
		.map(|(name, code)| (name.to_string(), code.to_string()))
		.collect()
}

/// 依存先の初期化は親より先で、二つの経路があっても一度だけ。
#[test]
fn shared_dependency_runs_once_in_source_order() {
	let mut host = files(&[
		("main.js", "import('./surface.js');"),
		(
			"surface.js",
			r#"
			import { left } from "./z.js";
			import { right } from "./a.js";
			export function mount() { return left + right; }
		"#,
		),
		(
			"z.js",
			"import { item } from './common.js'; export const left = item();",
		),
		(
			"a.js",
			"import { item } from './common.js'; export const right = item();",
		),
		("common.js", "export function item() { return 1; }"),
	]);

	compact_web_host(&mut host).unwrap();
	let code = &host["surface.js"];

	assert_eq!(host.len(), 2);
	assert_eq!(code.matches("function item(").count(), 1);
	assert!(code.find("function item").unwrap() < code.find("const left").unwrap());
	assert!(code.find("const left").unwrap() < code.find("const right").unwrap());
	assert_eq!(code.matches("export").count(), 1);
	assert!(code.contains("export function mount()"));
}

/// 起動と共用するファイルや、必要なアプリだけが使うメディアは巻き込まない。
#[test]
fn startup_modules_and_optional_features_stay_separate() {
	let mut host = files(&[
		(
			"surface.js",
			r#"import { draw } from "./draw.js"; export function mount() { draw(); }"#,
		),
		(
			"draw.js",
			r#"
			import { show } from "./diagnostics.js";
			import { load } from "./engine.js";
			export function draw() { show(load()); }
		"#,
		),
		(
			"diagnostics.js",
			"export function show(value) { console.log(value); }",
		),
		(
			"engine.js",
			"export function load() { return import.meta.url; }",
		),
		(
			"features.js",
			"export { play as imports } from './media.js';",
		),
		("media.js", "export function play() {}"),
	]);

	compact_web_host(&mut host).unwrap();
	let code = &host["surface.js"];

	assert_eq!(host.len(), 5);
	assert!(!host.contains_key("draw.js"));
	assert!(code.contains("./diagnostics.js") && code.contains("./engine.js"));
	assert!(!code.contains("import.meta") && !code.contains("play()"));
	assert!(host["engine.js"].contains("import.meta.url"));
	assert!(host["features.js"].contains("./media.js"));
}

/// 別のファイルの宣言が大域変数を隠す場合も、同一名を宣言し直す場合も拒む。
#[test]
fn detects_accidental_capture_and_duplicate_names() {
	for statement in ["const helper = 2;", "const other = helper();"] {
		let mut host = files(&[
			("surface.js", &format!("import './part.js'; {statement}")),
			("part.js", "const helper = () => 42;"),
		]);

		assert!(compact_web_host(&mut host).is_err(), "{statement}");
	}

	let mut repeated = files(&[
		("surface.js", "import './part.js'; var name = 2;"),
		("part.js", "var name = 1;"),
	]);

	assert!(compact_web_host(&mut repeated).is_err());
}

/// 読み込みの対象は配布一覧の中の、直接宣言された同名の変数や関数に絞る。
#[test]
fn rejects_unsupported_links() {
	for statement in [
		"import { absent } from './part.js';",
		"import { draw as render } from './part.js';",
		"import * as part from './part.js';",
		"import './missing.js';",
		"import '../part.js';",
		"export * from './part.js';",
		"import './surface.js';",
		"import('./part.js');",
		"const where = import.meta.url;",
	] {
		let mut host = files(&[
			("surface.js", statement),
			("part.js", "export function draw() {}"),
		]);

		assert!(compact_web_host(&mut host).is_err(), "{statement}");
	}
}
