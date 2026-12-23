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
		"velix/history",
		"history.ts",
		include_str!("../../../packages/velix/src/history.ts"),
	),
	(
		"velix/navigation",
		"navigation.ts",
		include_str!("../../../packages/velix/src/navigation.ts"),
	),
	(
		"velix/router",
		"router.ts",
		include_str!("../../../packages/velix/src/router.ts"),
	),
	(
		"velix/routes",
		"routes.ts",
		include_str!("../../../packages/velix/src/routes.ts"),
	),
	(
		"velix/operation",
		"operation.ts",
		include_str!("../../../packages/velix/src/operation.ts"),
	),
	(
		"velix/storage-data",
		"storage-data.ts",
		include_str!("../../../packages/velix/src/storage-data.ts"),
	),
	(
		"velix/device",
		"device.ts",
		include_str!("../../../packages/velix/src/device.ts"),
	),
	(
		"velix/storage",
		"storage.ts",
		include_str!("../../../packages/velix/src/storage.ts"),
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

/// アプリに必要な部分だけを変換し、依存先と一緒に再利用する。
pub(crate) struct Embedded {
	pub module: Module,
	pub imports: Vec<script::Import>,
}

/// 組み込みの ID なら、最初に参照された時点で診断も含めて一度だけ変換する。
pub(crate) fn lookup(name: &str) -> Option<Result<&'static Embedded, &'static Diagnostics>> {
	static CACHE: [OnceLock<Result<Embedded, Diagnostics>>; SDK_SOURCES.len()] =
		[const { OnceLock::new() }; SDK_SOURCES.len()];
	let index = SDK_SOURCES.iter().position(|(id, _, _)| *id == name)?;
	let (id, file, source) = SDK_SOURCES[index];
	let result = CACHE[index].get_or_init(|| {
		// SDK 内の import は組み込み ID だけなのでプロジェクトのルートは不要。
		let compiled = script::compile(Path::new(""), file, source).map_err(Diagnostics)?;
		Ok(Embedded {
			module: Module {
				id: id.to_string(),
				code: compiled.code,
				map: compiled.map,
			},
			imports: compiled.imports,
		})
	});
	Some(result.as_ref())
}
