//! import の指定子とファイルのパスを id に解決する。

use std::path::{Component, Path, PathBuf};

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
		Some(id) if is_css(&id) || SCRIPTS.iter().any(|ext| id.ends_with(&format!(".{ext}"))) => {
			Ok(id)
		}
		Some(id) => Err(format!(
			"cannot import \"{id}\": only TypeScript, JavaScript and CSS files are supported"
		)),
		None => Err(format!("cannot find \"{specifier}\"")),
	}
}

/// ファイル監視が通知したパスの id。プロジェクト外なら `None`。
/// ファイルは既に無いことがある。
pub(crate) fn id_of(root: &Path, path: &Path) -> Option<String> {
	let absolute = root.join(path);
	// まだ存在する部分のシンボリックリンク(macOS の /tmp など)を解決する。
	let mut existing = absolute.as_path();
	let mut missing = Vec::new();
	let real = loop {
		if let Ok(real) = existing.canonicalize() {
			break real;
		}
		missing.push(existing.file_name()?);
		existing = existing.parent()?;
	};
	let full = missing.iter().rev().fold(real, |mut path: PathBuf, name| {
		path.push(name);
		path
	});
	let parts: Option<Vec<&str>> = full
		.strip_prefix(root)
		.ok()?
		.components()
		.map(|c| match c {
			Component::Normal(name) => name.to_str(),
			_ => None,
		})
		.collect();
	Some(parts?.join("/"))
}
