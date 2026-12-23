use std::path::{Component, Path, PathBuf};

/// Modules the SDK provides. They are imported by these exact names.
pub(crate) const SDK_IDS: [&str; 2] = ["velix", "velix/jsx-runtime"];

const SCRIPTS: [&str; 4] = ["tsx", "ts", "jsx", "js"];

pub(crate) fn is_css(id: &str) -> bool {
    id.ends_with(".css")
}

/// Turns the specifier written in `importer` into an id.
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
    // TypeScript projects may write `./a.js` for `a.ts`.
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

/// The id of a path reported by a file watcher, or `None` if it is outside the
/// project. The file may no longer exist.
pub(crate) fn id_of(root: &Path, path: &Path) -> Option<String> {
    let absolute = root.join(path);
    // Resolve symlinks (such as /tmp on macOS) in the part that still exists.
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

/// 入口と依存の両方で、正規化した実体がルート内の通常ファイルかを調べる。
/// キャッシュ済みでも、保存操作でリンクに差し替わる可能性がある。
pub(crate) fn local_file(root: &Path, id: &str) -> Result<PathBuf, String> {
	let relative = Path::new(id);
	if id.contains('\\') || relative.components().any(|c| !matches!(c, Component::Normal(_))) {
		return Err("プロジェクト内の相対パスを指定してください".into());
	}
	let path = root.join(relative).canonicalize().map_err(|e| format!("ファイルを確認できません ({e})"))?;
	if !path.starts_with(root) || !path.is_file() {
		return Err("プロジェクト外のファイルやディレクトリは読み込めません".into());
	}
	Ok(path)
}

/// エントリにはスクリプトだけを許可する。スタイルは import を通して読み込む。
pub(crate) fn is_script(id: &str) -> bool {
	id.rsplit_once('.').is_some_and(|(_, ext)| SCRIPTS.contains(&ext))
}
