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
		"velix/camera",
		"camera.ts",
		include_str!("../../../packages/velix/src/camera.ts"),
	),
	(
		"velix/camera-mock",
		"camera-mock.ts",
		include_str!("../../../packages/velix/src/camera-mock.ts"),
	),
	(
		"velix/camera-size",
		"camera-size.ts",
		include_str!("../../../packages/velix/src/camera-size.ts"),
	),
	(
		"velix/camera-web",
		"camera-web.ts",
		include_str!("../../../packages/velix/src/camera-web.ts"),
	),
	(
		"velix/clipboard",
		"clipboard.ts",
		include_str!("../../../packages/velix/src/clipboard.ts"),
	),
	(
		"velix/environment",
		"environment.ts",
		include_str!("../../../packages/velix/src/environment.ts"),
	),
	(
		"velix/haptics",
		"haptics.ts",
		include_str!("../../../packages/velix/src/haptics.ts"),
	),
	(
		"velix/notification-data",
		"notification-data.ts",
		include_str!("../../../packages/velix/src/notification-data.ts"),
	),
	(
		"velix/notifications",
		"notifications.ts",
		include_str!("../../../packages/velix/src/notifications.ts"),
	),
	(
		"velix/notification-mock",
		"notification-mock.ts",
		include_str!("../../../packages/velix/src/notification-mock.ts"),
	),
	(
		"velix/file-data",
		"file-data.ts",
		include_str!("../../../packages/velix/src/file-data.ts"),
	),
	(
		"velix/file-web",
		"file-web.ts",
		include_str!("../../../packages/velix/src/file-web.ts"),
	),
	(
		"velix/files",
		"files.ts",
		include_str!("../../../packages/velix/src/files.ts"),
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

/// 副作用のない再公開専用モジュールに限り、公開名と実装の対応を返す。
fn device_module(name: &oxc::ast::ast::ImportDeclarationSpecifier<'_>) -> Option<&'static str> {
	use oxc::ast::ast::ImportDeclarationSpecifier::ImportSpecifier;
	let ImportSpecifier(item) = name else {
		return None;
	};
	match crate::module::name_of(&item.imported).as_str() {
		"Platform" | "Keyboard" | "SystemTheme" => Some("velix/environment"),
		"DeviceError" => Some("velix/operation"),
		"Camera" => Some("velix/camera"),
		"Clipboard" => Some("velix/clipboard"),
		"Haptics" => Some("velix/haptics"),
		"FileSystem" | "createMemoryFileSystem" => Some("velix/files"),
		_ => None,
	}
}

/// 型を取り除いた後の名前付き import を実装ごとに分ける。
/// 名前空間、未知の公開名、再公開では元のモジュールを残す。
pub(crate) fn split_device_imports<'a>(
	allocator: &'a oxc::allocator::Allocator,
	program: &mut oxc::ast::ast::Program<'a>,
) {
	use oxc::allocator::{CloneIn, Vec as ArenaVec};
	use oxc::ast::ast::Statement;
	let is_device = |s: &Statement| {
		matches!(s, Statement::ImportDeclaration(import)
		if import.source.value.as_str() == Some("velix/device") && import.with_clause.is_none())
	};
	if !program.body.iter().any(is_device) {
		return;
	}
	let new_body = ArenaVec::with_capacity_in(program.body.len(), &allocator);
	for statement in std::mem::replace(&mut program.body, new_body) {
		if is_device(&statement)
			&& let Statement::ImportDeclaration(import) = &statement
			&& let Some(items) = &import.specifiers
			&& !items.is_empty()
			&& let Some(targets) = items.iter().map(device_module).collect::<Option<Vec<_>>>()
		{
			let mut used = Vec::new();
			for target in targets {
				if used.contains(&target) {
					continue;
				}
				used.push(target);
				let mut part = import.clone_in(allocator);
				part.source.value = target.into();
				part.source.raw = None;
				if let Some(names) = &mut part.specifiers {
					names.retain(|item| device_module(item) == Some(target));
				}
				program.body.push(Statement::ImportDeclaration(part));
			}
		} else {
			program.body.push(statement);
		}
	}
}
