//! npm パッケージの読み込み、分岐の除去、使う公開名の取り込み、検査を確かめる。

use ruvo_compiler::Compiler;
use std::fs;
use tempfile::TempDir;

/// 指定したファイルを持つ一時プロジェクトを作る。
fn project(files: &[(&str, &str)]) -> TempDir {
	let dir = tempfile::tempdir().unwrap();

	for (path, body) in files {
		let full = dir.path().join(path);

		fs::create_dir_all(full.parent().unwrap()).unwrap();
		fs::write(full, body).unwrap();
	}

	dir
}

/// Node.js 向けのパッケージを読み、使わない分岐は入れず、気になる処理を知らせる。
#[test]
fn raw_npm_packages() {
	let dir = project(&[
		(
			"src/App.tsx",
			"import make from \"plain\";\nimport * as tools from \"tools\";\nexport default function App() { return <text>{make()}{tools.used()}</text>; }\n",
		),
		(
			"node_modules/plain/package.json",
			r#"{"name":"plain","version":"1.0.0","browser":{"./node.js":"./web.js","secret":false},"scripts":{"postinstall":"node x.js"}}"#,
		),
		(
			"node_modules/plain/index.js",
			"if (process.env.NODE_ENV !== \"production\") { require(\"./dev\"); }\nconst Events = require(\"events\");\nrequire(\"fs\");\nrequire(\"node:path\");\nrequire(\"secret\");\nrequire(\"./node\");\nmodule.exports = () => { fetch(\"https://example.com/a\"); eval(\"1\"); return new Events(); };\n",
		),
		("node_modules/plain/dev.js", "module.exports = 1;\n"),
		("node_modules/plain/node.js", "module.exports = 1;\n"),
		("node_modules/plain/web.js", "module.exports = 2;\n"),
		(
			"node_modules/tools/package.json",
			r#"{"name":"tools","version":"1.0.0","sideEffects":false,"module":"index.js"}"#,
		),
		(
			"node_modules/tools/index.js",
			"export { used } from \"./used.js\";\nexport { unused } from \"./unused.js\";\n",
		),
		(
			"node_modules/tools/used.js",
			"export const used = () => 1;\n",
		),
		(
			"node_modules/tools/unused.js",
			"export const unused = () => 2;\n",
		),
	]);
	let mut compiler = Compiler::new(dir.path(), "src/App.tsx");
	let update = compiler.build_all().unwrap();
	let ids: Vec<&str> = update.modules.iter().map(|m| m.id.as_str()).collect();

	for expected in [
		"ruvo-node:events",
		"ruvo-node:path",
		"ruvo-node:empty",
		"node_modules/plain/web.js",
		"node_modules/tools/used.js",
	] {
		assert!(ids.contains(&expected), "{expected}: {ids:?}");
	}

	for absent in [
		"node_modules/plain/dev.js",
		"node_modules/plain/node.js",
		"node_modules/tools/unused.js",
		"node_modules/tools/index.js",
	] {
		assert!(!ids.contains(&absent), "{absent}");
	}

	let reports = compiler.package_report();

	assert_eq!(reports.len(), 1);
	let text = format!("{:?}", reports[0].findings);

	for expected in ["postinstall", "example.com", "eval", "(fs)"] {
		assert!(text.contains(expected), "{text}");
	}
}
