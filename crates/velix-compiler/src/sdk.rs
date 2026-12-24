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
		"velix/core",
		"core.ts",
		include_str!("../../../packages/velix/src/core.ts"),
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
		"velix/restore",
		"restore.ts",
		include_str!("../../../packages/velix/src/restore.ts"),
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
		"velix/deadline",
		"deadline.ts",
		include_str!("../../../packages/velix/src/deadline.ts"),
	),
	(
		"velix/network",
		"network.ts",
		include_str!("../../../packages/velix/src/network.ts"),
	),
	(
		"velix/network-data",
		"network-data.ts",
		include_str!("../../../packages/velix/src/network-data.ts"),
	),
	(
		"velix/network-mock",
		"network-mock.ts",
		include_str!("../../../packages/velix/src/network-mock.ts"),
	),
	(
		"velix/network-web",
		"network-web.ts",
		include_str!("../../../packages/velix/src/network-web.ts"),
	),
	(
		"velix/websocket",
		"websocket.ts",
		include_str!("../../../packages/velix/src/websocket.ts"),
	),
	(
		"velix/prompt",
		"prompt.ts",
		include_str!("../../../packages/velix/src/prompt.ts"),
	),
	(
		"velix/secrets",
		"secrets.ts",
		include_str!("../../../packages/velix/src/secrets.ts"),
	),
	(
		"velix/secret-data",
		"secret-data.ts",
		include_str!("../../../packages/velix/src/secret-data.ts"),
	),
	(
		"velix/secret-mock",
		"secret-mock.ts",
		include_str!("../../../packages/velix/src/secret-mock.ts"),
	),
	(
		"velix/biometrics",
		"biometrics.ts",
		include_str!("../../../packages/velix/src/biometrics.ts"),
	),
	(
		"velix/biometric-data",
		"biometric-data.ts",
		include_str!("../../../packages/velix/src/biometric-data.ts"),
	),
	(
		"velix/biometric-mock",
		"biometric-mock.ts",
		include_str!("../../../packages/velix/src/biometric-mock.ts"),
	),
	(
		"velix/file-picker",
		"file-picker.ts",
		include_str!("../../../packages/velix/src/file-picker.ts"),
	),
	(
		"velix/file-picker-data",
		"file-picker-data.ts",
		include_str!("../../../packages/velix/src/file-picker-data.ts"),
	),
	(
		"velix/file-picker-mock",
		"file-picker-mock.ts",
		include_str!("../../../packages/velix/src/file-picker-mock.ts"),
	),
	(
		"velix/share",
		"share.ts",
		include_str!("../../../packages/velix/src/share.ts"),
	),
	(
		"velix/share-data",
		"share-data.ts",
		include_str!("../../../packages/velix/src/share-data.ts"),
	),
	(
		"velix/share-mock",
		"share-mock.ts",
		include_str!("../../../packages/velix/src/share-mock.ts"),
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
		"velix/media",
		"media.ts",
		include_str!("../../../packages/velix/src/media.ts"),
	),
	(
		"velix/audio",
		"audio.ts",
		include_str!("../../../packages/velix/src/audio.ts"),
	),
	(
		"velix/video",
		"video.ts",
		include_str!("../../../packages/velix/src/video.ts"),
	),
	(
		"velix/location",
		"location.ts",
		include_str!("../../../packages/velix/src/location.ts"),
	),
	(
		"velix/location-data",
		"location-data.ts",
		include_str!("../../../packages/velix/src/location-data.ts"),
	),
	(
		"velix/location-web",
		"location-web.ts",
		include_str!("../../../packages/velix/src/location-web.ts"),
	),
	(
		"velix/location-mock",
		"location-mock.ts",
		include_str!("../../../packages/velix/src/location-mock.ts"),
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
		"velix/clipboard-mock",
		"clipboard-mock.ts",
		include_str!("../../../packages/velix/src/clipboard-mock.ts"),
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
		"velix/menu",
		"menu.ts",
		include_str!("../../../packages/velix/src/menu.ts"),
	),
	(
		"velix/window",
		"window.ts",
		include_str!("../../../packages/velix/src/window.ts"),
	),
	(
		"velix/screen",
		"screen.ts",
		include_str!("../../../packages/velix/src/screen.ts"),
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
		"velix/widgets",
		"widgets.ts",
		include_str!("../../../packages/velix/src/widgets.ts"),
	),
	(
		"velix/native",
		"native.ts",
		include_str!("../../../packages/velix/src/native.ts"),
	),
	(
		"velix/contacts",
		"contacts.ts",
		include_str!("../../../packages/velix/src/contacts.ts"),
	),
	(
		"velix/calendar",
		"calendar.ts",
		include_str!("../../../packages/velix/src/calendar.ts"),
	),
	(
		"velix/photos",
		"photos.ts",
		include_str!("../../../packages/velix/src/photos.ts"),
	),
	(
		"velix/motion",
		"motion.ts",
		include_str!("../../../packages/velix/src/motion.ts"),
	),
	(
		"velix/live-activities",
		"live-activities.ts",
		include_str!("../../../packages/velix/src/live-activities.ts"),
	),
	(
		"velix/purchases",
		"purchases.ts",
		include_str!("../../../packages/velix/src/purchases.ts"),
	),
	(
		"velix/app-review",
		"app-review.ts",
		include_str!("../../../packages/velix/src/app-review.ts"),
	),
	(
		"velix/system",
		"system.ts",
		include_str!("../../../packages/velix/src/system.ts"),
	),
	(
		"velix/events",
		"events.ts",
		include_str!("../../../packages/velix/src/events.ts"),
	),
	(
		"velix/events-web",
		"events-web.ts",
		include_str!("../../../packages/velix/src/events-web.ts"),
	),
	(
		"velix/bottom-tabs",
		"bottom-tabs.ts",
		include_str!("../../../packages/velix/src/bottom-tabs.ts"),
	),
	(
		"velix/windows",
		"windows.ts",
		include_str!("../../../packages/velix/src/windows.ts"),
	),
	(
		"velix/background-tasks",
		"background-tasks.ts",
		include_str!("../../../packages/velix/src/background-tasks.ts"),
	),
	(
		"velix/push",
		"push.ts",
		include_str!("../../../packages/velix/src/push.ts"),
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
		"velix/react",
		"react.ts",
		include_str!("../../../packages/velix/src/react.ts"),
	),
	(
		"velix/solid",
		"solid.ts",
		include_str!("../../../packages/velix/src/solid.ts"),
	),
	(
		"velix/jsx-runtime",
		"jsx-runtime.ts",
		include_str!("../../../packages/velix/src/jsx-runtime.ts"),
	),
	(
		"velix/canvas",
		"canvas.ts",
		include_str!("../../../packages/velix/src/canvas.ts"),
	),
	(
		"velix/controls",
		"controls.ts",
		include_str!("../../../packages/velix/src/controls.ts"),
	),
	(
		"velix/form",
		"form.ts",
		include_str!("../../../packages/velix/src/form.ts"),
	),
	(
		"velix/locale",
		"locale.ts",
		include_str!("../../../packages/velix/src/locale.ts"),
	),
	(
		"velix/format",
		"format.ts",
		include_str!("../../../packages/velix/src/format.ts"),
	),
	(
		"velix/i18n",
		"i18n.ts",
		include_str!("../../../packages/velix/src/i18n.ts"),
	),
	(
		"velix/theme",
		"theme.ts",
		include_str!("../../../packages/velix/src/theme.ts"),
	),
	(
		"velix/resource",
		"resource.ts",
		include_str!("../../../packages/velix/src/resource.ts"),
	),
	(
		"velix/suspense",
		"suspense.ts",
		include_str!("../../../packages/velix/src/suspense.ts"),
	),
	(
		"velix/persisted",
		"persisted.ts",
		include_str!("../../../packages/velix/src/persisted.ts"),
	),
	(
		"velix/feedback",
		"feedback.ts",
		include_str!("../../../packages/velix/src/feedback.ts"),
	),
	(
		"velix/linking",
		"linking.ts",
		include_str!("../../../packages/velix/src/linking.ts"),
	),
	(
		"velix/database",
		"database.ts",
		include_str!("../../../packages/velix/src/database.ts"),
	),
	(
		"velix/refresh",
		"refresh.ts",
		include_str!("../../../packages/velix/src/refresh.ts"),
	),
	(
		"velix/overlay",
		"overlay.ts",
		include_str!("../../../packages/velix/src/overlay.ts"),
	),
	(
		"velix/context-menu",
		"context-menu.ts",
		include_str!("../../../packages/velix/src/context-menu.ts"),
	),
	(
		"velix/picker",
		"picker.ts",
		include_str!("../../../packages/velix/src/picker.ts"),
	),
	(
		"velix/list",
		"list.ts",
		include_str!("../../../packages/velix/src/list.ts"),
	),
	(
		"velix/layout",
		"layout.ts",
		include_str!("../../../packages/velix/src/layout.ts"),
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

/// SDK で副作用と公開名を確認済みの窓口だけ、実装のモジュールへ振り分ける。
fn implementation(
	source: &str,
	name: &oxc::ast::ast::ImportDeclarationSpecifier<'_>,
) -> Option<&'static str> {
	use oxc::ast::ast::ImportDeclarationSpecifier::ImportSpecifier;
	let ImportSpecifier(item) = name else {
		return None;
	};

	match (source, crate::module::name_of(&item.imported).as_str()) {
		("velix", "animate" | "spring") => Some("velix/animation"),
		("velix", "Canvas") => Some("velix/canvas"),
		("velix", "createForm") => Some("velix/form"),
		("velix", "Linking") => Some("velix/linking"),
		("velix", "openDatabase") => Some("velix/database"),
		("velix", "RefreshView") => Some("velix/refresh"),
		("velix", "createI18n" | "systemLocale") => Some("velix/i18n"),
		("velix", "localeDirection") => Some("velix/locale"),
		("velix", "createTheme") => Some("velix/theme"),
		("velix", "useResource") => Some("velix/resource"),
		("velix", "createResource" | "lazy") => Some("velix/suspense"),
		("velix", "persisted") => Some("velix/persisted"),
		("velix", "alertDialog" | "confirmDialog" | "FeedbackHost" | "showToast") => {
			Some("velix/feedback")
		}
		("velix", "VirtualList") => Some("velix/list"),
		(
			"velix",
			"__velixStart" | "getViewport" | "onAppEvent" | "render" | "useViewport" | "Fragment"
			| "createElement" | "ErrorBoundary" | "Suspense" | "batch" | "computed" | "effect"
			| "state" | "useEffect" | "useState" | "createContext" | "useContext" | "useRef"
			| "useMemo" | "useCallback" | "useReducer" | "View" | "Text" | "Button" | "Input"
			| "TextArea" | "Image",
		) => Some("velix/core"),
		(
			"velix",
			"Column" | "Container" | "Divider" | "Grid" | "List" | "Row" | "SafeAreaView"
			| "ScrollView" | "Spacer" | "Stack",
		) => Some("velix/layout"),
		(
			"velix",
			"Checkbox" | "Icon" | "Progress" | "Radio" | "Skeleton" | "Slider" | "Spinner"
			| "Switch",
		) => Some("velix/controls"),
		("velix", "Dialog" | "Drawer" | "Modal" | "Sheet") => Some("velix/overlay"),
		("velix", "DatePicker" | "Select" | "Tabs" | "TimePicker") => Some("velix/picker"),
		("velix", "OS" | "Platform")
		| ("velix/device", "AppState" | "OS" | "Platform" | "Keyboard" | "SystemTheme") => {
			Some("velix/environment")
		}
		("velix/device", "DeviceError") => Some("velix/operation"),
		("velix/device", "Location") => Some("velix/location"),
		("velix/device", "Network") => Some("velix/network"),
		("velix/device", "SecureStorage") => Some("velix/secrets"),
		("velix/device", "Biometrics") => Some("velix/biometrics"),
		("velix/device", "Share") => Some("velix/share"),
		("velix/device", "FilePicker") => Some("velix/file-picker"),
		("velix/device", "Audio") => Some("velix/audio"),
		("velix/device", "Camera") => Some("velix/camera"),
		("velix/device", "Clipboard") => Some("velix/clipboard"),
		("velix/device", "Haptics") => Some("velix/haptics"),
		("velix/device", "Screen") => Some("velix/screen"),
		("velix/device", "Window") => Some("velix/window"),
		("velix/device", "MenuBar") => Some("velix/menu"),
		("velix/device", "FileSystem" | "createMemoryFileSystem") => Some("velix/files"),
		_ => None,
	}
}

/// 型を取り除いた後の名前付き import を実装ごとに分ける。
/// 名前空間、未知の公開名、再公開では元のモジュールを残す。
pub(crate) fn split_imports<'a>(
	allocator: &'a oxc::allocator::Allocator,
	program: &mut oxc::ast::ast::Program<'a>,
) {
	use oxc::allocator::{CloneIn, Vec as ArenaVec};
	use oxc::ast::ast::Statement;
	let candidate = |s: &Statement| {
		matches!(s, Statement::ImportDeclaration(import)
		if matches!(import.source.value.as_str(), Some("velix" | "velix/device"))
			&& import.with_clause.is_none())
	};

	if !program.body.iter().any(candidate) {
		return;
	}

	let new_body = ArenaVec::with_capacity_in(program.body.len(), &allocator);

	for statement in std::mem::replace(&mut program.body, new_body) {
		if candidate(&statement)
			&& let Statement::ImportDeclaration(import) = &statement
			&& let Some(source) = import.source.value.as_str()
			&& let Some(items) = &import.specifiers
			&& !items.is_empty()
			&& let Some(targets) = items
				.iter()
				.map(|item| implementation(source, item))
				.collect::<Option<Vec<_>>>()
		{
			// 画面の接続は従来どおり補間の前に一度行う。補間だけを使う場合も必要。
			let mut used = Vec::new();
			let init = (source == "velix").then_some("velix/core");

			for target in init.into_iter().chain(targets) {
				if used.contains(&target) {
					continue;
				}

				used.push(target);
				let mut part = import.clone_in(allocator);

				part.source.value = target.into();
				part.source.raw = None;

				if let Some(names) = &mut part.specifiers {
					names.retain(|item| implementation(source, item) == Some(target));

					if names.is_empty() {
						part.specifiers = None;
					}
				}

				program.body.push(Statement::ImportDeclaration(part));
			}
		} else {
			program.body.push(statement);
		}
	}
}
