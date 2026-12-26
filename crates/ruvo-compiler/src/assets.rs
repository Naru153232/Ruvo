//! 画像、フォント、音声、動画の import を、id を表すモジュールと中身の asset に分ける。

use std::fs;
use std::path::Path;

use ruvo_protocol::{ASSET_PREFIX, Asset};

use crate::script::Script;
use crate::{Diagnostic, diagnostics, module};

/// asset として送る拡張子。大文字小文字は区別しない。
const EXTENSIONS: [&str; 14] = [
	"png", "jpg", "jpeg", "webp", "gif", "svg", "ttf", "otf", "ttc", "mp3", "m4a", "aac", "wav",
	"mp4",
];

/// 1 ファイルの上限。更新は 1 つの WebSocket フレームで送るため。
const LIMIT: u64 = 8 * 1024 * 1024;

/// asset の id かどうか。
pub(crate) fn is_asset(id: &str) -> bool {
	id.rsplit_once('.').is_some_and(|(_, extension)| {
		EXTENSIONS
			.iter()
			.any(|known| extension.eq_ignore_ascii_case(known))
	})
}

/// ファイルを読んで、送る asset を作る。
pub(crate) fn read(root: &Path, id: &str) -> Result<Asset, Diagnostic> {
	let path = root.join(id);
	let cannot = |e: std::io::Error| diagnostics::whole_file(id, format!("cannot read: {e}"));

	if fs::metadata(&path).map_err(cannot)?.len() > LIMIT {
		return Err(diagnostics::whole_file(
			id,
			"assets larger than 8 MiB are not supported",
		));
	}

	Ok(Asset {
		id: id.to_string(),
		data: fs::read(&path).map_err(cannot)?,
	})
}

/// `import` した値になる文字列を default export するモジュール。
pub(crate) fn script(id: &str) -> Script {
	let value = module::quote(&format!("{ASSET_PREFIX}{id}"));

	Script {
		uses_public_env: false,
		code: module::to_function_body(&format!("export default {value};\n")),
		ui: None,
		map: None,
		imports: Vec::new(),
	}
}
