//! `ruvo update` の npm の依存の更新と、版が変わったパッケージの一覧。

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::Result;
use serde_json::Value;

use crate::package_manager as manager;

/// JSON のファイルを読む。読めなければ `None`。
fn json(path: &Path) -> Option<Value> {
	serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

/// package.json に書かれた依存の名前。
fn declared(root: &Path) -> Vec<String> {
	let Some(package) = json(&root.join("package.json")) else {
		return Vec::new();
	};

	["dependencies", "devDependencies", "optionalDependencies"]
		.iter()
		.filter_map(|group| package[group].as_object())
		.flat_map(|group| group.keys().cloned())
		.collect()
}

/// 入っている依存の版。ワークスペースでは、親のフォルダーにまとめて置かれる。
pub fn installed(root: &Path) -> BTreeMap<String, String> {
	declared(root)
		.into_iter()
		.filter_map(|name| {
			let version = root.ancestors().find_map(|folder| {
				let package = json(&folder.join("node_modules").join(&name).join("package.json"))?;

				package["version"].as_str().map(str::to_owned)
			})?;

			Some((name, version))
		})
		.collect()
}

/// package.json の版の範囲の中で、依存をすべて新しくする。
pub fn update_all(root: &Path) -> Result<()> {
	let names = declared(root);

	if names.is_empty() {
		return Ok(());
	}

	let name = manager::select(root);
	let command = manager::update_command(name);
	let mut args = vec![command];

	// yarn 2 以降の `up` は範囲を超えて上げるので、`-R` で範囲の中にとどめる。
	if command == "up" {
		args.push("-R");
		args.extend(names.iter().map(String::as_str));
	}

	manager::run(root, name, &args)
}

/// 版が変わった依存を 1 行ずつにする。
pub fn changes(before: &BTreeMap<String, String>, after: &BTreeMap<String, String>) -> Vec<String> {
	after
		.iter()
		.filter_map(|(name, new)| match before.get(name) {
			Some(old) if old == new => None,
			Some(old) => Some(format!("{name} {old} → {new}")),
			None => Some(format!("{name} {new}")),
		})
		.collect()
}
