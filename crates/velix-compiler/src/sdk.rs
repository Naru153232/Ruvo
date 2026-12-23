//! SDK を compiler に埋め込み、アプリが `node_modules` なしで動くようにする。

use std::path::Path;

use crate::{Module, script};

/// SDK の全モジュールを変換して返す。
pub(crate) fn modules() -> Vec<Module> {
	[
		(
			"velix",
			"index.ts",
			include_str!("../../../packages/velix/src/index.ts"),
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
	]
	.into_iter()
	.map(|(id, file, source)| {
		// SDK は自分自身を id で import するだけなので root は要らない。
		let compiled = script::compile(Path::new(""), file, source)
			.unwrap_or_else(|e| panic!("velix SDK {file}: {e:?}"));
		Module {
			id: id.to_string(),
			code: compiled.code,
			map: compiled.map,
		}
	})
	.collect()
}
