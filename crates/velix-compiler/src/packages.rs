//! `node_modules` にある npm パッケージの import を解決する。
//!
//! プロジェクトの中の `node_modules` だけを探す。ES モジュールの入口を優先し、
//! なければ CommonJS の入口を使う。

use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::resolve::{join, local_file, probe};

/// `exports` で選ぶ条件。ES モジュールの入口がなければ CommonJS の `require` を使う。
/// `solid` は、DOM を直接作るコードへ変換する前の JSX を指す。
const CONDITIONS: [&str; 5] = ["velix", "solid", "import", "require", "default"];

/// `importer` に近い `node_modules` から順に `specifier` を探して id を返す。
pub(crate) fn resolve(root: &Path, importer: &str, specifier: &str) -> Result<String, String> {
	let (name, subpath) = split(specifier).ok_or_else(|| missing(specifier))?;
	let mut dirs: Vec<&str> = importer.split('/').collect();

	while dirs.pop().is_some() {
		let mut parts = dirs.clone();

		parts.extend(["node_modules", name]);
		let package = parts.join("/");

		if root.join(&package).is_dir() {
			return in_package(root, &package, subpath, specifier);
		}
	}

	Err(missing(specifier))
}

/// 見つからないときの説明。
fn missing(specifier: &str) -> String {
	format!("cannot find \"{specifier}\" in node_modules")
}

/// パッケージ名と、その中のパスに分ける。`@scope/name` は 2 区切りが名前。
fn split(specifier: &str) -> Option<(&str, &str)> {
	let segments = if specifier.starts_with('@') { 2 } else { 1 };
	let end = specifier
		.match_indices('/')
		.nth(segments - 1)
		.map_or(specifier.len(), |(i, _)| i);
	let name = &specifier[..end];
	let complete = name.split('/').count() == segments
		&& name
			.split('/')
			.all(|part| !matches!(part, "" | "." | ".." | "@"))
		&& !specifier.contains([':', '\\']);

	(complete && !name.is_empty()).then(|| (name, specifier[end..].trim_start_matches('/')))
}

/// パッケージのディレクトリ `package` の中で `subpath` が指すファイル。
fn in_package(
	root: &Path,
	package: &str,
	subpath: &str,
	specifier: &str,
) -> Result<String, String> {
	let metadata = format!("{package}/package.json");
	let manifest: Value = if root
		.join(&metadata)
		.try_exists()
		.map_err(|e| e.to_string())?
	{
		match fs::read_to_string(local_file(root, &metadata)?) {
			Ok(text) => serde_json::from_str(&text)
				.map_err(|e| format!("invalid {package}/package.json: {e}"))?,
			Err(error) => return Err(format!("cannot read {metadata}: {error}")),
		}
	} else {
		Value::Null
	};
	let inside = |path: &str| {
		join(package, path)
			.filter(|base| base.starts_with(&format!("{package}/")) || base == package)
			.ok_or_else(|| format!("\"{path}\" points outside {package}"))
	};
	let found = match manifest.get("exports") {
		// `exports` があるパッケージは、書かれた入口だけを公開する。
		Some(exports) if !exports.is_null() => {
			let target = exported(exports, subpath)
				.ok_or_else(|| format!("\"{specifier}\" is not listed in the package's exports"))?;
			let file = inside(&target)?;

			root.join(&file).is_file().then_some(file)
		}
		_ if !subpath.is_empty() => probe(root, &inside(subpath)?),
		_ => {
			let main = ["module", "main"]
				.iter()
				.find_map(|key| manifest.get(key)?.as_str());

			probe(root, &inside(main.unwrap_or("index"))?)
		}
	};

	found.ok_or_else(|| missing(specifier))
}

/// `exports` の中で `subpath` に対応するファイル。`./a/*` の形にも対応する。
fn exported(exports: &Value, subpath: &str) -> Option<String> {
	let key = if subpath.is_empty() {
		".".to_string()
	} else {
		format!("./{subpath}")
	};
	let paths = exports
		.as_object()
		.filter(|map| map.keys().all(|k| k.starts_with('.')));
	let Some(paths) = paths else {
		return (key == ".").then(|| condition(exports)).flatten();
	};

	if let Some(value) = paths.get(&key) {
		return condition(value);
	}

	// 前半が長い指定ほど優先する。
	paths
		.iter()
		.filter_map(|(pattern, value)| {
			let (head, tail) = pattern.split_once('*')?;
			let middle = key.strip_prefix(head)?.strip_suffix(tail)?;

			Some((head.len(), condition(value)?.replace('*', middle)))
		})
		.max_by_key(|(length, _)| *length)
		.map(|(_, target)| target)
}

/// 条件の入れ子をたどって、使うファイルを選ぶ。
fn condition(value: &Value) -> Option<String> {
	match value {
		Value::String(path) => Some(path.clone()),
		Value::Array(items) => items.iter().find_map(condition),
		// JSON のキーの順は保たれないので、`default` が最後になる順で探す。
		Value::Object(map) => CONDITIONS
			.iter()
			.filter_map(|name| map.get(*name))
			.find_map(condition),
		_ => None,
	}
}
