//! パッケージとアプリに足す全体の値、Node.js の代わり、package.json の `imports` を確かめる。

use ruvo_compiler::Compiler;
use std::collections::HashMap;
use std::fs;
use tempfile::TempDir;

/// `src/App.tsx` の内容と、`lib` というパッケージのファイルを持つプロジェクトを作る。
fn project(app: &str, files: &[(&str, &str)]) -> TempDir {
	let dir = tempfile::tempdir().unwrap();
	let write = |path: &str, body: &str| {
		let full = dir.path().join(path);

		fs::create_dir_all(full.parent().unwrap()).unwrap();
		fs::write(full, body).unwrap();
	};

	write("src/App.tsx", app);

	for (path, body) in files {
		write(&format!("node_modules/{path}"), body);
	}

	dir
}

/// すべてのモジュールを変換し、id と変換後のコードの組にする。
fn build(dir: &TempDir) -> HashMap<String, String> {
	let update = Compiler::new(dir.path(), "src/App.tsx")
		.build_all()
		.unwrap();

	update
		.modules
		.into_iter()
		.map(|module| (module.id, module.code))
		.collect()
}

const USES_LIB: &str =
	"import * as lib from \"lib\";\nexport default () => <text>{String(lib)}</text>;\n";

/// 使う機能だけを足し、`typeof` で調べるだけの名前では足さない。
#[test]
fn adds_only_used_globals() {
	let dir = project(
		USES_LIB,
		&[(
			"lib/index.js",
			"export const a = () => new URL(\"https://example.com\");\n\
			 export const b = typeof fetch;\n\
			 export const c = () => globalThis.crypto.randomUUID();\n\
			 export const d = (TextEncoder) => new TextEncoder();\n",
		)],
	);
	let modules = build(&dir);

	assert!(modules.contains_key("ruvo-web:url"));
	assert!(modules.contains_key("ruvo-web:crypto"));
	assert!(!modules.contains_key("ruvo-web:fetch"));
	assert!(!modules.contains_key("ruvo-web:text"));
	assert!(!modules.contains_key("ruvo-node:buffer"));
	// 行番号がずれないよう、同じ行の前に足す。
	assert!(
		modules["node_modules/lib/index.js"]
			.lines()
			.next()
			.unwrap()
			.starts_with("__import(\"ruvo-web:")
	);
}

/// アプリ自身のコードにも同じ機能を足す。使わなければ何も入れない。
#[test]
fn adds_globals_to_app_code() {
	let used = build(&project(
		"export default () => <text>{btoa(\"a\")}</text>;\nfetch(\"https://example.com\");\n",
		&[],
	));
	let unused = build(&project("export default () => <text>a</text>;\n", &[]));

	assert!(used.contains_key("ruvo-web:text"));
	assert!(used.contains_key("ruvo-web:fetch"));
	assert!(!unused.keys().any(|id| id.starts_with("ruvo-web:")));
}

/// パッケージには DOM がないと知らせ、`Buffer` と `process` を渡す。
#[test]
fn gives_packages_node_globals() {
	let modules = build(&project(
		USES_LIB,
		&[(
			"lib/index.js",
			"module.exports = [typeof window, Buffer.from(\"a\"), process.nextTick, global];\n",
		)],
	));
	let code = &modules["node_modules/lib/index.js"];

	assert!(code.contains("const window = undefined;"), "{code}");
	assert!(code.contains("const global = globalThis;"), "{code}");
	assert!(modules.contains_key("ruvo-node:buffer"));
	assert!(modules.contains_key("ruvo-node:process"));
}

/// `#` で始まる名前は、条件を選んでパッケージの中のファイルにする。
#[test]
fn resolves_package_imports() {
	let modules = build(&project(
		USES_LIB,
		&[
			(
				"lib/package.json",
				r##"{"name":"lib","imports":{"#a":{"node":"./node.js","default":"./web.js"},"#in/*":"./in/*.js"}}"##,
			),
			(
				"lib/index.js",
				"export { a } from \"#a\";\nexport { b } from \"#in/b\";\n",
			),
			("lib/node.js", "export const a = 1;\n"),
			("lib/web.js", "export const a = 2;\n"),
			("lib/in/b.js", "export const b = 3;\n"),
		],
	));

	assert!(modules.contains_key("node_modules/lib/web.js"));
	assert!(modules.contains_key("node_modules/lib/in/b.js"));
	assert!(!modules.contains_key("node_modules/lib/node.js"));
}

/// なくてもよい部品の読み込みは止めず、必ず読む部品がないときは知らせる。
#[test]
fn optional_requires_do_not_stop_the_build() {
	let modules = build(&project(
		USES_LIB,
		&[(
			"lib/index.js",
			"try { require(\"absent\"); } catch {}\nmodule.exports = 1;\n",
		)],
	));
	let required = project(USES_LIB, &[("lib/index.js", "require(\"absent\");\n")]);
	let error = Compiler::new(required.path(), "src/App.tsx")
		.build_all()
		.expect_err("ない部品を読めた");

	assert!(modules.contains_key("ruvo-node:missing"));
	assert!(error.to_string().contains("absent"), "{error}");
}

/// アプリは、中身のある Node.js の代わりだけを読める。
#[test]
fn app_code_imports_provided_builtins() {
	let modules = build(&project(
		"import { createHash } from \"node:crypto\";\nexport default () => <text>{typeof createHash}</text>;\n",
		&[],
	));
	let files = project(
		"import fs from \"node:fs\";\nexport default () => <text>{typeof fs}</text>;\n",
		&[],
	);

	assert!(modules.contains_key("ruvo-node:crypto"));
	assert!(
		Compiler::new(files.path(), "src/App.tsx")
			.build_all()
			.is_err()
	);
}

/// `assert/strict` は、厳しく比べる側を別のモジュールとして読む。
#[test]
fn strict_assert_is_a_separate_module() {
	let modules = build(&project(
		USES_LIB,
		&[(
			"lib/index.js",
			"module.exports = require(\"node:assert/strict\");\n",
		)],
	));

	assert!(modules["ruvo-node:assert/strict"].contains(".strict"));
	assert!(modules.contains_key("ruvo-node:assert"));
	assert!(modules["node_modules/lib/index.js"].contains("ruvo-node:assert/strict"));
}

/// 用意した代わりどうしは、同じ名前のパッケージが入っていても、互いを直接読む。
#[test]
fn builtins_read_each_other_by_id() {
	for file in fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src/node")).unwrap() {
		let path = file.unwrap().path();

		if path.is_dir() {
			continue;
		}

		let source = fs::read_to_string(&path).unwrap();

		for (_, rest) in source.match_indices("require(\"").map(|(at, found)| {
			let after = &source[at + found.len()..];

			(at, after)
		}) {
			assert!(rest.starts_with("ruvo"), "{}: {rest:.40}", path.display());
		}
	}
}
