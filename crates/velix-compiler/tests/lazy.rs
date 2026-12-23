//! 遅延評価する依存もビルド時に検証し、配布と保存時の差分に含める。

use std::fs;
use velix_compiler::{Compiler, NativeFeatures};

/// TS の型だけの import を消し、関数内の対象とその依存を圧縮後も保持する。
#[test]
fn lazy_modules_keep_dependencies_and_native_features() {
	let root = tempfile::tempdir().unwrap();
	let src = root.path().join("src");

	fs::create_dir(&src).unwrap();
	fs::write(
		src.join("app.ts"),
		r#"
		type T = typeof import("velix/notifications");
		export const read = async () => (await import("./detail.js")).title;
		export const open = () => import("./detail").then(m => m.open());
		export const data = () => import("./data.json");
		export const style = () => import("./theme.module.css");
		"#,
	)
	.unwrap();
	fs::write(
		src.join("detail.ts"),
		r#"import { FileSystem } from "velix/device";
		import "./page.css";
		export const title = "遅延";
		export const open = () => FileSystem.list();"#,
	)
	.unwrap();
	fs::write(src.join("page.css"), ".page {}").unwrap();
	fs::write(src.join("theme.module.css"), ".title {}").unwrap();
	fs::write(src.join("data.json"), r#"{"ok": true}"#).unwrap();
	let files = Compiler::new(root.path(), "src/app.ts")
		.build_all()
		.unwrap();
	let find = |id| files.modules.iter().find(|m| m.id == id);
	let app = find("src/app.ts").unwrap();

	assert!(app.map.is_some());
	assert_eq!(
		app.code
			.matches(r#"__importAsync("src/detail.ts")"#)
			.count(),
		2
	);
	assert!(app.code.contains(r#"__importAsync("src/data.json")"#));
	assert!(
		app.code
			.contains(r#"__importAsync("src/theme.module.css")"#)
	);
	assert!(find("velix/notifications").is_none());
	assert_eq!(files.styles.len(), 2);
	let bundle = files.package(true, true).unwrap();

	assert!(bundle.code.contains("src/detail.ts"));
	let arena = oxc::allocator::Allocator::default();
	let parsed =
		oxc::parser::Parser::new(&arena, &bundle.code, oxc::span::SourceType::mjs()).parse();

	assert!(parsed.diagnostics.is_empty() && parsed.module_record.dynamic_imports.is_empty());
	assert_eq!(
		bundle.features,
		NativeFeatures {
			files: true,
			..Default::default()
		}
	);
}

/// 遅延先の静的依存も遅らせ、別経路から先に読む共有ファイルと循環参照を除く。
#[test]
fn reports_only_exclusively_lazy_modules() {
	let root = tempfile::tempdir().unwrap();

	for (name, source) in [
		(
			"app.ts",
			"import './common'; export const open = () => import('./page');",
		),
		("common.ts", "export const shared = 1;"),
		(
			"page.ts",
			"import './data'; import './common'; export const more = () => import('./next');",
		),
		("data.ts", "import './page'; export const item = 1;"),
		("next.ts", "import './app'; import './data';"),
	] {
		fs::write(root.path().join(name), source).unwrap();
	}

	let files = Compiler::new(root.path(), "app.ts").build_all().unwrap();

	for tree_shaking in [true, false] {
		let bundle = files.package(tree_shaking, true).unwrap();

		assert_eq!(
			bundle.lazy_modules.unwrap(),
			["data.ts", "next.ts", "page.ts"]
		);
	}
}

/// 手で構築した UpdateSet に生の import 式があれば、圧縮の有無によらず拒否する。
#[test]
fn packaged_code_cannot_use_native_import() {
	let mut files = velix_compiler::UpdateSet {
		entry: "app".into(),
		..Default::default()
	};

	files.modules.push(velix_compiler::Module {
		id: "app".into(),
		code: "function open() { return import(getPath()); }".into(),
		map: None,
	});

	for minify in [true, false] {
		let error = files.bundle_with_options(true, minify).unwrap_err();

		assert!(error.0[0].message.contains("unresolved dynamic import"));
	}
}

/// 文字列以外の式、外部コード、属性、通常の CSS と予約名がホストに渡らない。
#[test]
fn unsafe_or_unsupported_forms_have_source_locations() {
	let root = tempfile::tempdir().unwrap();

	fs::write(root.path().join("page.css"), ".page {}").unwrap();

	for (source, part) in [
		("import(id)", "string literal"),
		("import(`./${id}`)", "string literal"),
		("import('./' + id)", "string literal"),
		("import('./app', { with: {} })", "options"),
		("import('https://example.invalid/m.js')", "cannot find"),
		("import('data:text/javascript,1')", "cannot find"),
		("import('../outside')", "outside"),
		("import('./unavailable')", "cannot find"),
		("import('./page.css')", "static import"),
		("(__importAsync) => import('./app')", "reserved"),
		("await import('./app')", "top-level await"),
	] {
		let code = format!("// 位置の検査\nexport const a = {source};");

		fs::write(root.path().join("app.ts"), code).unwrap();
		let errors = Compiler::new(root.path(), "app.ts")
			.build_all()
			.unwrap_err();
		let error = &errors.0[0];

		assert!(error.message.contains(part), "{source}: {error:?}");
		assert_eq!(error.line, Some(2));
		assert!(error.column.unwrap() > 1);
	}
}

/// 実行前でも移動と削除を検出し、解決できなかった保存では最後の成功状態を保つ。
#[test]
fn lazy_paths_follow_edits_and_removal() {
	let root = tempfile::tempdir().unwrap();
	let entry = root.path().join("app.ts");
	let detail = root.path().join("detail.ts");

	fs::write(&entry, "export const page = () => import('./detail');").unwrap();
	fs::write(&detail, "export const n = 1;").unwrap();
	let mut compiler = Compiler::new(root.path(), "app.ts");
	let initial = compiler.build_all().unwrap();

	fs::remove_file(&detail).unwrap();
	assert!(compiler.apply_changes(&[detail]).is_err());
	assert_eq!(compiler.snapshot().unwrap(), initial);
	let next = root.path().join("detail.tsx");

	fs::write(&next, "export const n = 2;").unwrap();
	let moved = compiler.apply_changes(&[next]).unwrap();

	assert_eq!(moved.removed, ["detail.ts"]);
	assert_eq!(moved.modules.len(), 2);
	assert!(
		moved
			.modules
			.iter()
			.any(|m| m.code.contains(r#"__importAsync("detail.tsx")"#))
	);
	fs::write(&entry, "export const page = () => 1;").unwrap();
	let removed = compiler.apply_changes(&[entry]).unwrap();

	assert_eq!(removed.removed, ["detail.tsx"]);
}
