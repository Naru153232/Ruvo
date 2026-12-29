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

/// 同じ更新時刻・同じ長さでも分割した公開名のソースを使い回さない。
#[test]
fn fresh_exports_even_with_identical_metadata() {
	use std::fs::{File, FileTimes};

	let body = |value: u8| {
		format!(
			"/*{}*/\nexport const value = {value};\n",
			"a".repeat(128 * 1024)
		)
	};
	let file = "node_modules/tool/index.js";
	let dir = project(&[
		(
			"entry.ts",
			"import {value} from 'tool';export default value;",
		),
		(
			"node_modules/tool/package.json",
			r#"{"name":"tool","type":"module","module":"index.js","sideEffects":false}"#,
		),
		(file, &body(1)),
	]);
	let cache = tempfile::tempdir().unwrap();
	let mut compiler = Compiler::new(dir.path(), "entry.ts").with_cache(cache.path());
	let before = compiler.build_all().unwrap();
	let path = dir.path().join(file);
	let stamp = fs::metadata(&path).unwrap().modified().unwrap();

	fs::write(&path, body(2)).unwrap();
	File::options()
		.write(true)
		.open(&path)
		.unwrap()
		.set_times(FileTimes::new().set_modified(stamp))
		.unwrap();
	let delta = compiler.apply_changes(&[path]).unwrap();
	let after = compiler.snapshot().unwrap();
	let new_compiler = Compiler::new(dir.path(), "entry.ts")
		.with_cache(cache.path())
		.build_all()
		.unwrap();

	assert_eq!(delta.modules.len(), 1);
	assert!(delta.modules[0].code.contains("value = 2"));
	assert_ne!(before.modules, after.modules);
	assert_eq!(new_compiler.modules, after.modules);
	assert_eq!(compiler.build_all().unwrap().modules, after.modules);
}

/// 再公開先のファイルが同じでも、公開名だけ変われば取り込む側のコードを更新する。
#[test]
fn retargeted_export_in_the_same_file() {
	let index = "node_modules/tools/index.js";
	let first = r#"export { one as value } from "./parts.js";"#;
	let second = r#"export { two as value } from "./parts.js";"#;
	let dir = project(&[
		(
			"entry.ts",
			"import {value} from 'tools'; export default () => value;",
		),
		(
			"node_modules/tools/package.json",
			r#"{"name":"tools","version":"1.0.0","sideEffects":false,"module":"index.js"}"#,
		),
		(index, first),
		(
			"node_modules/tools/parts.js",
			"export const one=1; export const two=2;",
		),
	]);
	let root = dir.path();
	let file = root.join(index);
	let cache = tempfile::tempdir().unwrap();
	let cached = || Compiler::new(root, "entry.ts").with_cache(cache.path());
	let mut compiler = cached();
	let old = compiler.build_all().unwrap();

	// 値を切り替える前は再公開をたどる import も保存分を使える。
	let mut same = cached();

	assert_eq!(same.build_all().unwrap().modules, old.modules);
	assert_eq!(same.cache_stats().rejected, 0);
	assert!(same.cache_stats().hits >= 2);

	fs::write(&file, second).unwrap();
	let diff = compiler.apply_changes(std::slice::from_ref(&file)).unwrap();
	let fresh = Compiler::new(root, "entry.ts").build_all().unwrap();

	assert_eq!(diff.modules.len(), 1);
	assert_eq!(diff.modules[0].id, "entry.ts");
	assert!(diff.modules[0].code.contains(".two"));
	assert_eq!(compiler.snapshot().unwrap().modules, fresh.modules);

	// 別のコンパイラによる読み込みと、同じコンパイラの全変換でも、直前の保存分を見直す。
	fs::write(&file, first).unwrap();
	assert_eq!(cached().build_all().unwrap().modules, old.modules);
	fs::write(&file, second).unwrap();
	assert_eq!(compiler.build_all().unwrap().modules, fresh.modules);
}
