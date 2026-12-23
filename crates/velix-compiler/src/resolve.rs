//! import の指定子とファイルのパスを id に解決する。

use std::path::{Path, PathBuf};

use crate::assets::is_asset;
use crate::packages;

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
		if specifier.starts_with('/') || specifier.starts_with('#') {
			return Err(format!(
				"cannot import \"{specifier}\": this form is not supported"
			));
		}
		return packages::resolve(root, importer, specifier).and_then(supported);
	}

	let folder = importer.rsplit_once('/').map_or("", |(folder, _)| folder);
	let base = join(folder, specifier)
		.ok_or_else(|| format!("\"{specifier}\" points outside the project"))?;
	probe(root, &base)
		.ok_or_else(|| format!("cannot find \"{specifier}\""))
		.and_then(supported)
}

/// `base` に `path` をつなぐ。プロジェクトの外に出るなら None。
pub(crate) fn join(base: &str, path: &str) -> Option<String> {
	let mut parts: Vec<&str> = base.split('/').filter(|part| !part.is_empty()).collect();
	for part in path.split('/') {
		match part {
			"" | "." => {}
			".." => {
				parts.pop()?;
			}
			name => parts.push(name),
		}
	}
	Some(parts.join("/"))
}

/// `base` そのもの、拡張子を補ったもの、ディレクトリの index の順に、あるファイルを返す。
pub(crate) fn probe(root: &Path, base: &str) -> Option<String> {
	let mut candidates = vec![base.to_string()];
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
	candidates.into_iter().find(|id| root.join(id).is_file())
}

/// import できる種類のファイルかを調べる。
fn supported(id: String) -> Result<String, String> {
	let script = ["mjs"]
		.iter()
		.chain(SCRIPTS.iter())
		.any(|ext| id.ends_with(&format!(".{ext}")));
	if script || is_css(&id) || is_asset(&id) || id.ends_with(DATA) {
		Ok(id)
	} else {
		Err(format!(
			"cannot import \"{id}\": only scripts, CSS, JSON, images and fonts are supported"
		))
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
