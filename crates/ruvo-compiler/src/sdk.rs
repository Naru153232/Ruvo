//! SDK を compiler に埋め込み、アプリが `node_modules` なしで動くようにする。

use std::path::Path;
use std::sync::OnceLock;

use crate::{Diagnostics, Module, script};

/// モジュール ID、型検査用のファイル名、埋め込んだ TS ソース。雛形と変換で共有する。
pub const SDK_SOURCES: &[(&str, &str, &str)] = &[
	(
		"ruvo",
		"index.ts",
		include_str!("../../../packages/ruvo/src/index.ts"),
	),
	(
		"ruvo/core",
		"core.ts",
		include_str!("../../../packages/ruvo/src/core.ts"),
	),
	(
		"ruvo/animation",
		"animation.ts",
		include_str!("../../../packages/ruvo/src/animation.ts"),
	),
	(
		"ruvo/app",
		"app.ts",
		include_str!("../../../packages/ruvo/src/app.ts"),
	),
	(
		"ruvo/native-event",
		"native-event.ts",
		include_str!("../../../packages/ruvo/src/native-event.ts"),
	),
	(
		"ruvo/responder",
		"responder.ts",
		include_str!("../../../packages/ruvo/src/responder.ts"),
	),
	(
		"ruvo/history",
		"history.ts",
		include_str!("../../../packages/ruvo/src/history.ts"),
	),
	(
		"ruvo/navigation",
		"navigation.ts",
		include_str!("../../../packages/ruvo/src/navigation.ts"),
	),
	(
		"ruvo/router",
		"router.ts",
		include_str!("../../../packages/ruvo/src/router.ts"),
	),
	(
		"ruvo/restore",
		"restore.ts",
		include_str!("../../../packages/ruvo/src/restore.ts"),
	),
	(
		"ruvo/routes",
		"routes.ts",
		include_str!("../../../packages/ruvo/src/routes.ts"),
	),
	(
		"ruvo/operation",
		"operation.ts",
		include_str!("../../../packages/ruvo/src/operation.ts"),
	),
	(
		"ruvo/storage-data",
		"storage-data.ts",
		include_str!("../../../packages/ruvo/src/storage-data.ts"),
	),
	(
		"ruvo/deadline",
		"deadline.ts",
		include_str!("../../../packages/ruvo/src/deadline.ts"),
	),
	(
		"ruvo/network",
		"network.ts",
		include_str!("../../../packages/ruvo/src/network.ts"),
	),
	(
		"ruvo/network-data",
		"network-data.ts",
		include_str!("../../../packages/ruvo/src/network-data.ts"),
	),
	(
		"ruvo/network-mock",
		"network-mock.ts",
		include_str!("../../../packages/ruvo/src/network-mock.ts"),
	),
	(
		"ruvo/network-web",
		"network-web.ts",
		include_str!("../../../packages/ruvo/src/network-web.ts"),
	),
	(
		"ruvo/websocket",
		"websocket.ts",
		include_str!("../../../packages/ruvo/src/websocket.ts"),
	),
	(
		"ruvo/prompt",
		"prompt.ts",
		include_str!("../../../packages/ruvo/src/prompt.ts"),
	),
	(
		"ruvo/secrets",
		"secrets.ts",
		include_str!("../../../packages/ruvo/src/secrets.ts"),
	),
	(
		"ruvo/secret-data",
		"secret-data.ts",
		include_str!("../../../packages/ruvo/src/secret-data.ts"),
	),
	(
		"ruvo/secret-mock",
		"secret-mock.ts",
		include_str!("../../../packages/ruvo/src/secret-mock.ts"),
	),
	(
		"ruvo/biometrics",
		"biometrics.ts",
		include_str!("../../../packages/ruvo/src/biometrics.ts"),
	),
	(
		"ruvo/biometric-data",
		"biometric-data.ts",
		include_str!("../../../packages/ruvo/src/biometric-data.ts"),
	),
	(
		"ruvo/biometric-mock",
		"biometric-mock.ts",
		include_str!("../../../packages/ruvo/src/biometric-mock.ts"),
	),
	(
		"ruvo/file-picker",
		"file-picker.ts",
		include_str!("../../../packages/ruvo/src/file-picker.ts"),
	),
	(
		"ruvo/file-picker-data",
		"file-picker-data.ts",
		include_str!("../../../packages/ruvo/src/file-picker-data.ts"),
	),
	(
		"ruvo/file-picker-mock",
		"file-picker-mock.ts",
		include_str!("../../../packages/ruvo/src/file-picker-mock.ts"),
	),
	(
		"ruvo/share",
		"share.ts",
		include_str!("../../../packages/ruvo/src/share.ts"),
	),
	(
		"ruvo/share-data",
		"share-data.ts",
		include_str!("../../../packages/ruvo/src/share-data.ts"),
	),
	(
		"ruvo/share-mock",
		"share-mock.ts",
		include_str!("../../../packages/ruvo/src/share-mock.ts"),
	),
	(
		"ruvo/device",
		"device.ts",
		include_str!("../../../packages/ruvo/src/device.ts"),
	),
	(
		"ruvo/storage",
		"storage.ts",
		include_str!("../../../packages/ruvo/src/storage.ts"),
	),
	(
		"ruvo/media",
		"media.ts",
		include_str!("../../../packages/ruvo/src/media.ts"),
	),
	(
		"ruvo/audio",
		"audio.ts",
		include_str!("../../../packages/ruvo/src/audio.ts"),
	),
	(
		"ruvo/video",
		"video.ts",
		include_str!("../../../packages/ruvo/src/video.ts"),
	),
	(
		"ruvo/location",
		"location.ts",
		include_str!("../../../packages/ruvo/src/location.ts"),
	),
	(
		"ruvo/location-data",
		"location-data.ts",
		include_str!("../../../packages/ruvo/src/location-data.ts"),
	),
	(
		"ruvo/location-web",
		"location-web.ts",
		include_str!("../../../packages/ruvo/src/location-web.ts"),
	),
	(
		"ruvo/location-mock",
		"location-mock.ts",
		include_str!("../../../packages/ruvo/src/location-mock.ts"),
	),
	(
		"ruvo/camera",
		"camera.ts",
		include_str!("../../../packages/ruvo/src/camera.ts"),
	),
	(
		"ruvo/camera-mock",
		"camera-mock.ts",
		include_str!("../../../packages/ruvo/src/camera-mock.ts"),
	),
	(
		"ruvo/camera-size",
		"camera-size.ts",
		include_str!("../../../packages/ruvo/src/camera-size.ts"),
	),
	(
		"ruvo/camera-web",
		"camera-web.ts",
		include_str!("../../../packages/ruvo/src/camera-web.ts"),
	),
	(
		"ruvo/clipboard-mock",
		"clipboard-mock.ts",
		include_str!("../../../packages/ruvo/src/clipboard-mock.ts"),
	),
	(
		"ruvo/clipboard",
		"clipboard.ts",
		include_str!("../../../packages/ruvo/src/clipboard.ts"),
	),
	(
		"ruvo/environment",
		"environment.ts",
		include_str!("../../../packages/ruvo/src/environment.ts"),
	),
	(
		"ruvo/haptics",
		"haptics.ts",
		include_str!("../../../packages/ruvo/src/haptics.ts"),
	),
	(
		"ruvo/menu",
		"menu.ts",
		include_str!("../../../packages/ruvo/src/menu.ts"),
	),
	(
		"ruvo/window",
		"window.ts",
		include_str!("../../../packages/ruvo/src/window.ts"),
	),
	(
		"ruvo/screen",
		"screen.ts",
		include_str!("../../../packages/ruvo/src/screen.ts"),
	),
	(
		"ruvo/notification-data",
		"notification-data.ts",
		include_str!("../../../packages/ruvo/src/notification-data.ts"),
	),
	(
		"ruvo/notifications",
		"notifications.ts",
		include_str!("../../../packages/ruvo/src/notifications.ts"),
	),
	(
		"ruvo/notification-mock",
		"notification-mock.ts",
		include_str!("../../../packages/ruvo/src/notification-mock.ts"),
	),
	(
		"ruvo/widgets",
		"widgets.ts",
		include_str!("../../../packages/ruvo/src/widgets.ts"),
	),
	(
		"ruvo/native",
		"native.ts",
		include_str!("../../../packages/ruvo/src/native.ts"),
	),
	(
		"ruvo/contacts",
		"contacts.ts",
		include_str!("../../../packages/ruvo/src/contacts.ts"),
	),
	(
		"ruvo/calendar",
		"calendar.ts",
		include_str!("../../../packages/ruvo/src/calendar.ts"),
	),
	(
		"ruvo/photos",
		"photos.ts",
		include_str!("../../../packages/ruvo/src/photos.ts"),
	),
	(
		"ruvo/photos-web",
		"photos-web.ts",
		include_str!("../../../packages/ruvo/src/photos-web.ts"),
	),
	(
		"ruvo/motion",
		"motion.ts",
		include_str!("../../../packages/ruvo/src/motion.ts"),
	),
	(
		"ruvo/live-activities",
		"live-activities.ts",
		include_str!("../../../packages/ruvo/src/live-activities.ts"),
	),
	(
		"ruvo/purchases",
		"purchases.ts",
		include_str!("../../../packages/ruvo/src/purchases.ts"),
	),
	(
		"ruvo/app-review",
		"app-review.ts",
		include_str!("../../../packages/ruvo/src/app-review.ts"),
	),
	(
		"ruvo/system",
		"system.ts",
		include_str!("../../../packages/ruvo/src/system.ts"),
	),
	(
		"ruvo/system-web",
		"system-web.ts",
		include_str!("../../../packages/ruvo/src/system-web.ts"),
	),
	(
		"ruvo/events",
		"events.ts",
		include_str!("../../../packages/ruvo/src/events.ts"),
	),
	(
		"ruvo/events-web",
		"events-web.ts",
		include_str!("../../../packages/ruvo/src/events-web.ts"),
	),
	(
		"ruvo/bottom-tabs",
		"bottom-tabs.ts",
		include_str!("../../../packages/ruvo/src/bottom-tabs.ts"),
	),
	(
		"ruvo/bottom-tab",
		"bottom-tab.ts",
		include_str!("../../../packages/ruvo/src/bottom-tab.ts"),
	),
	(
		"ruvo/tab",
		"tab.ts",
		include_str!("../../../packages/ruvo/src/tab.ts"),
	),
	(
		"ruvo/tab-items",
		"tab-items.ts",
		include_str!("../../../packages/ruvo/src/tab-items.ts"),
	),
	(
		"ruvo/symbol-view",
		"symbol-view.ts",
		include_str!("../../../packages/ruvo/src/symbol-view.ts"),
	),
	(
		"ruvo/glass-panel",
		"glass-panel.ts",
		include_str!("../../../packages/ruvo/src/glass-panel.ts"),
	),
	(
		"ruvo/native-tabs",
		"native-tabs.ts",
		include_str!("../../../packages/ruvo/src/native-tabs.ts"),
	),
	(
		"ruvo/windows",
		"windows.ts",
		include_str!("../../../packages/ruvo/src/windows.ts"),
	),
	(
		"ruvo/background-tasks",
		"background-tasks.ts",
		include_str!("../../../packages/ruvo/src/background-tasks.ts"),
	),
	(
		"ruvo/push",
		"push.ts",
		include_str!("../../../packages/ruvo/src/push.ts"),
	),
	(
		"ruvo/file-data",
		"file-data.ts",
		include_str!("../../../packages/ruvo/src/file-data.ts"),
	),
	(
		"ruvo/file-web",
		"file-web.ts",
		include_str!("../../../packages/ruvo/src/file-web.ts"),
	),
	(
		"ruvo/files",
		"files.ts",
		include_str!("../../../packages/ruvo/src/files.ts"),
	),
	(
		"ruvo/react",
		"react.ts",
		include_str!("../../../packages/ruvo/src/react.ts"),
	),
	(
		"ruvo/solid",
		"solid.ts",
		include_str!("../../../packages/ruvo/src/solid.ts"),
	),
	(
		"ruvo/jsx-runtime",
		"jsx-runtime.ts",
		include_str!("../../../packages/ruvo/src/jsx-runtime.ts"),
	),
	(
		"ruvo/markdown",
		"markdown.ts",
		include_str!("../../../packages/ruvo/src/markdown.ts"),
	),
	(
		"ruvo/markdown-parser",
		"markdown-parser.ts",
		include_str!("../../../packages/ruvo/src/markdown-parser.ts"),
	),
	(
		"ruvo/markdown-entities",
		"markdown-entities.ts",
		include_str!("../../../packages/ruvo/src/markdown-entities.ts"),
	),
	(
		"ruvo/markdown-html",
		"markdown-html.ts",
		include_str!("../../../packages/ruvo/src/markdown-html.ts"),
	),
	(
		"ruvo/markdown-highlight",
		"markdown-highlight.ts",
		include_str!("../../../packages/ruvo/src/markdown-highlight.ts"),
	),
	(
		"ruvo/section-list",
		"section-list.ts",
		include_str!("../../../packages/ruvo/src/section-list.ts"),
	),
	(
		"ruvo/pressable",
		"pressable.ts",
		include_str!("../../../packages/ruvo/src/pressable.ts"),
	),
	(
		"ruvo/pan-responder",
		"pan-responder.ts",
		include_str!("../../../packages/ruvo/src/pan-responder.ts"),
	),
	(
		"ruvo/image",
		"image.ts",
		include_str!("../../../packages/ruvo/src/image.ts"),
	),
	(
		"ruvo/canvas",
		"canvas.ts",
		include_str!("../../../packages/ruvo/src/canvas.ts"),
	),
	(
		"ruvo/controls",
		"controls.ts",
		include_str!("../../../packages/ruvo/src/controls.ts"),
	),
	(
		"ruvo/form",
		"form.ts",
		include_str!("../../../packages/ruvo/src/form.ts"),
	),
	(
		"ruvo/locale",
		"locale.ts",
		include_str!("../../../packages/ruvo/src/locale.ts"),
	),
	(
		"ruvo/messages",
		"messages.ts",
		include_str!("../../../packages/ruvo/src/messages.ts"),
	),
	(
		"ruvo/format",
		"format.ts",
		include_str!("../../../packages/ruvo/src/format.ts"),
	),
	(
		"ruvo/i18n",
		"i18n.ts",
		include_str!("../../../packages/ruvo/src/i18n.ts"),
	),
	(
		"ruvo/theme",
		"theme.ts",
		include_str!("../../../packages/ruvo/src/theme.ts"),
	),
	(
		"ruvo/resource",
		"resource.ts",
		include_str!("../../../packages/ruvo/src/resource.ts"),
	),
	(
		"ruvo/suspense",
		"suspense.ts",
		include_str!("../../../packages/ruvo/src/suspense.ts"),
	),
	(
		"ruvo/persisted",
		"persisted.ts",
		include_str!("../../../packages/ruvo/src/persisted.ts"),
	),
	(
		"ruvo/feedback",
		"feedback.ts",
		include_str!("../../../packages/ruvo/src/feedback.ts"),
	),
	(
		"ruvo/linking",
		"linking.ts",
		include_str!("../../../packages/ruvo/src/linking.ts"),
	),
	(
		"ruvo/database",
		"database.ts",
		include_str!("../../../packages/ruvo/src/database.ts"),
	),
	(
		"ruvo/refresh",
		"refresh.ts",
		include_str!("../../../packages/ruvo/src/refresh.ts"),
	),
	(
		"ruvo/overlay",
		"overlay.ts",
		include_str!("../../../packages/ruvo/src/overlay.ts"),
	),
	(
		"ruvo/context-menu",
		"context-menu.ts",
		include_str!("../../../packages/ruvo/src/context-menu.ts"),
	),
	(
		"ruvo/picker",
		"picker.ts",
		include_str!("../../../packages/ruvo/src/picker.ts"),
	),
	(
		"ruvo/list",
		"list.ts",
		include_str!("../../../packages/ruvo/src/list.ts"),
	),
	(
		"ruvo/app-info",
		"app-info.ts",
		include_str!("../../../packages/ruvo/src/app-info.ts"),
	),
	(
		"ruvo/splash",
		"splash.ts",
		include_str!("../../../packages/ruvo/src/splash.ts"),
	),
	(
		"ruvo/layout",
		"layout.ts",
		include_str!("../../../packages/ruvo/src/layout.ts"),
	),
	(
		"ruvo/props",
		"props.ts",
		include_str!("../../../packages/ruvo/src/props.ts"),
	),
	(
		"ruvo/reactive",
		"reactive.ts",
		include_str!("../../../packages/ruvo/src/reactive.ts"),
	),
	(
		"ruvo/render",
		"render.ts",
		include_str!("../../../packages/ruvo/src/render.ts"),
	),
	(
		"ruvo/runtime",
		"runtime.ts",
		include_str!("../../../packages/ruvo/src/runtime.ts"),
	),
	(
		"ruvo/state",
		"state.ts",
		include_str!("../../../packages/ruvo/src/state.ts"),
	),
];

/// アプリに必要な部分だけを変換し、依存先と一緒に再利用する。
pub(crate) struct Embedded {
	pub module: Module,
	pub imports: Vec<script::Import>,
}

/// 組み込みの ID なら、最初に参照された時点で診断も含めて一度だけ変換する。
pub(crate) fn lookup(name: &str) -> Option<Result<&'static Embedded, &'static Diagnostics>> {
	if crate::builtins::is_builtin(name) {
		return crate::builtins::lookup(name);
	}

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
		("ruvo", "animate" | "spring") => Some("ruvo/animation"),
		("ruvo", "Canvas") => Some("ruvo/canvas"),
		("ruvo", "createForm") => Some("ruvo/form"),
		("ruvo", "Linking") => Some("ruvo/linking"),
		("ruvo", "Markdown" | "parseMarkdown") => Some("ruvo/markdown"),
		("ruvo", "openDatabase") => Some("ruvo/database"),
		("ruvo", "RefreshView") => Some("ruvo/refresh"),
		("ruvo", "createI18n" | "systemLocale") => Some("ruvo/i18n"),
		("ruvo", "localeDirection") => Some("ruvo/locale"),
		("ruvo", "createTheme") => Some("ruvo/theme"),
		("ruvo", "useResource") => Some("ruvo/resource"),
		("ruvo", "createResource" | "lazy") => Some("ruvo/suspense"),
		("ruvo", "persisted") => Some("ruvo/persisted"),
		("ruvo", "alertDialog" | "confirmDialog" | "FeedbackHost" | "showToast") => {
			Some("ruvo/feedback")
		}
		("ruvo", "SectionList") => Some("ruvo/section-list"),
		("ruvo", "Pressable") => Some("ruvo/pressable"),
		("ruvo", "PanResponder") => Some("ruvo/pan-responder"),
		("ruvo", "GlassPanel") => Some("ruvo/glass-panel"),
		("ruvo", "BottomTab") => Some("ruvo/bottom-tab"),
		("ruvo", "Tab") => Some("ruvo/tab"),
		("ruvo", "SymbolView") => Some("ruvo/symbol-view"),
		("ruvo", "isSymbolAvailable") => Some("ruvo/symbol-view"),
		("ruvo", "VirtualList") => Some("ruvo/list"),
		(
			"ruvo",
			"__ruvoStart" | "getViewport" | "onAppEvent" | "render" | "useViewport" | "Fragment"
			| "createElement" | "ErrorBoundary" | "Suspense" | "batch" | "computed" | "effect"
			| "state" | "useEffect" | "useState" | "createContext" | "useContext" | "useRef"
			| "useMemo" | "useCallback" | "useReducer" | "View" | "Text" | "Button" | "Input"
			| "TextArea" | "Image" | "ImageBackground",
		) => Some("ruvo/core"),
		(
			"ruvo",
			"Column"
			| "Container"
			| "Divider"
			| "GlassView"
			| "Grid"
			| "KeyboardAvoidingView"
			| "List"
			| "Row"
			| "SafeAreaView"
			| "ScrollView"
			| "Spacer"
			| "Stack",
		) => Some("ruvo/layout"),
		(
			"ruvo",
			"Checkbox" | "Icon" | "Progress" | "Radio" | "Skeleton" | "Slider" | "Spinner"
			| "Switch",
		) => Some("ruvo/controls"),
		("ruvo", "Dialog" | "Drawer" | "Modal" | "Sheet") => Some("ruvo/overlay"),
		("ruvo", "SplashView") => Some("ruvo/splash"),
		("ruvo", "DatePicker" | "Select" | "Tabs" | "TimePicker") => Some("ruvo/picker"),
		("ruvo", "OS" | "Platform")
		| ("ruvo/device", "AppState" | "OS" | "Platform" | "Keyboard" | "SystemTheme") => {
			Some("ruvo/environment")
		}
		("ruvo/device", "DeviceError") => Some("ruvo/operation"),
		("ruvo/device", "Location") => Some("ruvo/location"),
		("ruvo/device", "Network") => Some("ruvo/network"),
		("ruvo/device", "SecureStorage") => Some("ruvo/secrets"),
		("ruvo/device", "Biometrics") => Some("ruvo/biometrics"),
		("ruvo/device", "Share") => Some("ruvo/share"),
		("ruvo/device", "FilePicker") => Some("ruvo/file-picker"),
		("ruvo/device", "Audio") => Some("ruvo/audio"),
		("ruvo/device", "Camera") => Some("ruvo/camera"),
		("ruvo/device", "Clipboard") => Some("ruvo/clipboard"),
		("ruvo/device", "Haptics") => Some("ruvo/haptics"),
		("ruvo/device", "Screen") => Some("ruvo/screen"),
		("ruvo/device", "Window") => Some("ruvo/window"),
		("ruvo/device", "MenuBar") => Some("ruvo/menu"),
		("ruvo/device", "FileSystem" | "createMemoryFileSystem") => Some("ruvo/files"),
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
		if matches!(import.source.value.as_str(), Some("ruvo" | "ruvo/device"))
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
			let init = (source == "ruvo").then_some("ruvo/core");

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
