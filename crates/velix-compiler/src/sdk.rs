//! SDK を compiler に埋め込み、アプリが `node_modules` なしで動くようにする。

use std::path::Path;
use std::sync::OnceLock;

use crate::{Diagnostics, Module, script};

/// モジュール ID、型検査用のファイル名、埋め込んだ TS ソース。雛形と変換で共有する。
pub const SDK_SOURCES: &[(&str, &str, &str)] = &[
	(
		"velix",
		"index.ts",
		include_str!("../../../packages/velix/src/index.ts"),
	),
	(
		"velix/animation",
		"animation.ts",
		include_str!("../../../packages/velix/src/animation.ts"),
	),
	(
		"velix/app",
		"app.ts",
		include_str!("../../../packages/velix/src/app.ts"),
	),
	(
		"velix/jsx-runtime",
		"jsx-runtime.ts",
		include_str!("../../../packages/velix/src/jsx-runtime.ts"),
	),
	(
		"velix/props",
		"props.ts",
		include_str!("../../../packages/velix/src/props.ts"),
	),
	(
		"velix/reactive",
		"reactive.ts",
		include_str!("../../../packages/velix/src/reactive.ts"),
	),
	(
		"velix/render",
		"render.ts",
		include_str!("../../../packages/velix/src/render.ts"),
	),
	(
		"velix/runtime",
		"runtime.ts",
		include_str!("../../../packages/velix/src/runtime.ts"),
	),
	(
		"velix/state",
		"state.ts",
		include_str!("../../../packages/velix/src/state.ts"),
	),
];

/// バイナリに含まれる SDK はプロセスの実行中に変わらないので、診断も含めて一度だけ変換する。
pub(crate) fn modules() -> Result<&'static [Module], Diagnostics> {
	static MODULES: OnceLock<Result<Vec<Module>, Diagnostics>> = OnceLock::new();
	MODULES
		.get_or_init(compile)
		.as_deref()
		.map_err(Clone::clone)
}

/// SDK の変換に失敗した場合はアプリ側のエラーと同じ形式で返す。
fn compile() -> Result<Vec<Module>, Diagnostics> {
	SDK_SOURCES
		.iter()
		.copied()
		.map(|(id, file, source)| {
			// SDK は自分自身を id で import するだけなので root は要らない。
			let compiled = script::compile(Path::new(""), file, source).map_err(Diagnostics)?;
			Ok(Module {
				id: id.to_string(),
				code: compiled.code,
				map: compiled.map,
			})
		})
		.collect()
}
