//! npm の公開名を切り出しても、状態を共有し、全変換と差分変換が同じ結果になることを確かめる。

use std::fs;

use ruvo_compiler::Compiler;
use tempfile::TempDir;

const ENTRY: &str = "app.ts";
const MODULE: &str = "node_modules/tools/index.js";
const MANIFEST: &str = "node_modules/tools/package.json";
const PURE: &str = r#"{"name":"tools","sideEffects":false,"module":"index.js"}"#;

/// 名前付きで取り込むパッケージを、独立した一時プロジェクトに置く。
fn project(entry: &str, body: &str) -> TempDir {
	let dir = tempfile::tempdir().unwrap();
	let root = dir.path();

	fs::create_dir_all(root.join("node_modules/tools")).unwrap();
	fs::write(root.join(ENTRY), entry).unwrap();
	fs::write(root.join(MANIFEST), PURE).unwrap();
	fs::write(root.join(MODULE), body).unwrap();

	dir
}

/// 実装を変えずに切り出しの対象になる大きさにする。
fn large(body: &str) -> String {
	format!("/*{}*/\n{body}", "a".repeat(35_000))
}

/// 状態を読み書きする関数と、その状態自身を別のモジュールに写さない。
#[test]
fn mutable_bindings_have_one_owner() {
	let body = large(
		r#"export const values = ["seed"];
		export function add(x) { values.push(x); }
		export function all() { return [...values]; }
		export const record = { values };
		"#,
	);

	for entry in [
		"import {add,all} from 'tools'; add('new'); console.log(all());",
		"import {add,values,record} from 'tools'; add('new'); console.log(record,values);",
		"import {add} from 'tools'; add('new'); import('tools').then(m=>m.all());",
		"import * as tools from 'tools'; tools.add('new'); console.log(tools.all());",
	] {
		let dir = project(entry, &body);
		let update = Compiler::new(dir.path(), ENTRY).build_all().unwrap();
		let modules: Vec<_> = update
			.modules
			.iter()
			.map(|module| module.id.as_str())
			.collect();

		assert_eq!(modules, [MODULE, ENTRY], "{entry}");
	}
}

/// 前回は分割できなかった公開名も毎回再判定する。保存先の再利用は差分変換に先立って検査する。
#[test]
fn cached_and_uncached_imports_cross_the_size_threshold_together() {
	let body = "export const label='a'; export function Icon() { return label; }";

	for entry in [
		"import {Icon} from 'tools'; export const value = Icon();",
		"import * as tools from 'tools'; export const value = tools.Icon();",
		"export {Icon} from 'tools';",
	] {
		let dir = project(entry, body);
		let root = dir.path();
		let cached = || Compiler::new(root, ENTRY).with_cache(root.join("cache"));
		let mut live = cached();
		let small = live.build_all().unwrap();

		assert!(small.modules.iter().any(|module| module.id == MODULE));
		fs::write(root.join(MODULE), large(body)).unwrap();
		let expected = Compiler::new(root, ENTRY).build_all().unwrap();

		assert!(
			expected
				.modules
				.iter()
				.any(|module| module.id.ends_with("?export=Icon"))
		);
		assert_eq!(cached().build_all().unwrap(), expected);
		live.apply_changes(&[MODULE.into()]).unwrap();
		assert_eq!(live.snapshot().unwrap(), expected);

		fs::write(root.join(MODULE), body).unwrap();
		assert_eq!(cached().build_all().unwrap(), small);
		live.apply_changes(&[MODULE.into()]).unwrap();
		assert_eq!(live.snapshot().unwrap(), small);
	}
}

/// 同じパスのまま一覧が再公開に変わった場合も、新しい経路に切り替える。
#[test]
fn cached_import_can_start_following_a_reexport() {
	let dir = project(
		"import {x} from 'tools'; console.log(x);",
		"export const x=1;",
	);
	let root = dir.path();
	let mut live = Compiler::new(root, ENTRY);

	live.build_all().unwrap();
	fs::write(root.join("node_modules/tools/x.js"), "export const x=2;").unwrap();
	fs::write(root.join(MODULE), "export {x} from './x.js';").unwrap();

	let update = live.apply_changes(&[MODULE.into()]).unwrap();

	assert_eq!(update.removed, [MODULE]);
	assert_eq!(
		live.snapshot().unwrap(),
		Compiler::new(root, ENTRY).build_all().unwrap()
	);
}
