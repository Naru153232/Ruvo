//! import の指定子とファイルのパスを id に解決する。

use std::path::{Path, PathBuf};

/// SDK が提供するモジュール。この名前で import する。
pub(crate) const SDK_IDS: [&str; 7] = [
	"velix",
	"velix/app",
	"velix/jsx-runtime",
	"velix/props",
	"velix/render",
	"velix/runtime",
	"velix/state",
];

/// 拡張子を書いて import できる、スクリプトと CSS 以外のファイル。
const DATA: &str = ".json";

const SCRIPTS: [&str; 4] = ["tsx", "ts", "jsx", "js"];

/// CSS の id かどうか。
pub(crate) fn is_css(id: &str) -> bool {
	id.ends_with(".css")
}

/// `importer` に書かれた指定子を id にする。
pub(crate) fn resolve(root: &Path, importer: &str, specifier: &str) -> Result<String, String> {
	if SDK_IDS.contains(&specifier) {
		return Ok(specifier.to_string());
	}
	if !(specifier.starts_with("./")
		|| specifier.starts_with("../")
		|| specifier == "."
		|| specifier == "..")
	{
		return Err(format!(
			"cannot import \"{specifier}\": only relative files, \"velix\" and \"velix/jsx-runtime\" are supported"
		));
	}

	let mut parts: Vec<&str> = importer.split('/').collect();
	parts.pop();
	for part in specifier.split('/') {
		match part {
			"" | "." => {}
			".." => {
				if parts.pop().is_none() {
					return Err(format!("\"{specifier}\" points outside the project"));
				}
			}
			name => parts.push(name),
		}
	}
	let base = parts.join("/");

	let mut candidates = vec![base.clone()];
	candidates.extend(SCRIPTS.iter().map(|ext| format!("{base}.{ext}")));
	// TypeScript では `a.ts` を `./a.js` と書くことがある。
	if let Some(stem) = base.strip_suffix(".js") {
		candidates.extend([format!("{stem}.ts"), format!("{stem}.tsx")]);
	}
	let index = if base.is_empty() {
		"index".to_string()
	} else {
		format!("{base}/index")
	};
	candidates.extend(SCRIPTS.iter().map(|ext| format!("{index}.{ext}")));

	match candidates.into_iter().find(|id| root.join(id).is_file()) {
		Some(id)
			if is_css(&id)
				|| id.ends_with(DATA)
				|| SCRIPTS.iter().any(|ext| id.ends_with(&format!(".{ext}"))) =>
		{
			Ok(id)
		}
		Some(id) => Err(format!(
			"cannot import \"{id}\": only TypeScript, JavaScript, CSS and JSON files are supported"
		)),
		None => Err(format!("cannot find \"{specifier}\"")),
	}
}

/// パスの実体の場所。シンボリックリンク(macOS の /tmp や import した別名)を解決する。
/// ファイルは既に無いことがあるので、存在する部分だけを解決する。
pub(crate) fn real_path(root: &Path, path: &Path) -> Option<PathBuf> {
	let absolute = root.join(path);
	let mut existing = absolute.as_path();
	let mut missing = Vec::new();
	let real = loop {
		if let Ok(real) = existing.canonicalize() {
			break real;
		}
		missing.push(existing.file_name()?);
		existing = existing.parent()?;
	};
	Some(missing.iter().rev().fold(real, |mut path, name| {
		path.push(name);
		path
	}))
}
