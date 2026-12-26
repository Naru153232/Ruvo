//! compiler の公開 API を一時ディレクトリのプロジェクトで検証する。

use ruvo_compiler::{Compiler, UpdateSet};
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

/// 指定したファイルを持つ一時プロジェクトを作る。
fn project(files: &[(&str, &str)]) -> TempDir {
	let dir = tempfile::tempdir().unwrap();

	for (path, body) in files {
		write(&dir, path, body);
	}

	dir
}

/// プロジェクト内にファイルを書く。
fn write(dir: &TempDir, path: &str, body: &str) {
	let full = dir.path().join(path);

	fs::create_dir_all(full.parent().unwrap()).unwrap();
	fs::write(full, body).unwrap();
}

/// update に含まれるモジュールの id。
fn module_ids(u: &UpdateSet) -> Vec<&str> {
	u.modules.iter().map(|m| m.id.as_str()).collect()
}

/// id のモジュールのコード。
fn code<'a>(u: &'a UpdateSet, id: &str) -> &'a str {
	&u.modules
		.iter()
		.find(|m| m.id == id)
		.unwrap_or_else(|| panic!("no module {id}"))
		.code
}

/// 基本のテスト用アプリ。
fn app() -> TempDir {
	project(&[
		(
			"src/main.tsx",
			"import { render } from \"ruvo\";\nimport { App } from \"./App\";\nimport \"./app.css\";\nrender(<App />);\n",
		),
		(
			"src/App.tsx",
			"import { label } from \"./util\";\nexport function App(): unknown { return <view class=\"a\"><text>{label}</text></view>; }\n",
		),
		(
			"src/util/index.ts",
			"export const label: string = \"hi\";\n",
		),
		("src/app.css", ".a { color: red; }\n"),
	])
}

/// 初回は到達できるモジュール、CSS、SDK を全部返す。
#[test]
fn first_build_sends_reachable_modules_styles_and_sdk() {
	let dir = app();
	let mut t = Compiler::new(dir.path(), "src/main.tsx");
	let u = t.build_all().unwrap();

	assert_eq!(u.entry, "src/main.tsx");
	let mut ids = module_ids(&u);

	ids.sort();
	// SDK の名前がアプリのパスより前に並ぶこともあるので、並び順で分けずに選び分ける。
	let (app_ids, sdk_ids): (Vec<&str>, Vec<&str>) =
		ids.iter().partition(|id| id.starts_with("src/"));
	assert_eq!(
		app_ids,
		["src/App.tsx", "src/main.tsx", "src/util/index.ts"]
	);
	// 残りは SDK のモジュール。
	assert!(
		sdk_ids
			.iter()
			.all(|id| *id == "ruvo" || id.starts_with("ruvo/")),
		"{ids:?}"
	);
	assert!(ids.contains(&"ruvo/jsx-runtime"));
	assert_eq!(u.styles.len(), 1);
	assert_eq!(u.styles[0].id, "src/app.css");
	assert_eq!(u.styles[0].css, ".a { color: red; }\n");
	assert!(u.removed.is_empty());
}

/// 型を除き、JSX を変換し、import を id にする。
#[test]
fn strips_types_compiles_jsx_and_resolves_imports_to_ids() {
	let dir = app();
	let u = Compiler::new(dir.path(), "src/main.tsx")
		.build_all()
		.unwrap();
	let main = code(&u, "src/main.tsx");

	assert!(main.contains("__import(\"src/App.tsx\")"), "{main}");
	assert!(main.contains("__import(\"ruvo/jsx-runtime\")"), "{main}");
	assert!(!main.contains("app.css"), "{main}");
	assert!(!main.contains("<App"), "{main}");
	let app = code(&u, "src/App.tsx");

	assert!(app.contains("__import(\"src/util/index.ts\")"), "{app}");
	assert!(!app.contains(": unknown"), "{app}");
	assert!(!code(&u, "src/util/index.ts").contains(": string"));
	let map = u
		.modules
		.iter()
		.find(|m| m.id == "src/App.tsx")
		.unwrap()
		.map
		.clone()
		.unwrap();

	assert!(map.contains("\"mappings\""), "{map}");
}

/// 型だけの import は消え、再エクスポートは解決する。
#[test]
fn type_only_imports_and_reexports() {
	let dir = project(&[
		(
			"main.ts",
			"import type { T } from \"./missing\";\nimport { U } from \"./types\";\nexport * from \"./a.js\";\nexport { b } from \"./b\";\nconst x: U | T = 1;\n",
		),
		("types.ts", "export type U = number;\n"),
		("a.ts", "export const a = 1;\n"),
		("b.js", "export const b = 2;\n"),
	]);
	let u = Compiler::new(dir.path(), "main.ts").build_all().unwrap();
	let main = code(&u, "main.ts");

	assert!(
		main.contains("__import(\"a.ts\")") && main.contains("__import(\"b.js\")"),
		"{main}"
	);
	assert!(
		!main.contains("types") && !main.contains("missing"),
		"{main}"
	);
	assert!(!module_ids(&u).contains(&"types.ts"));
}

/// 通知された変更分だけを返す。
#[test]
fn only_the_changed_module_is_sent() {
	let dir = app();
	let mut t = Compiler::new(dir.path(), "src/main.tsx");

	t.build_all().unwrap();
	write(&dir, "src/util/index.ts", "export const label = \"bye\";\n");
	// ディスク上は変えたが通知していないので、読み直してはいけない。
	write(
		&dir,
		"src/App.tsx",
		"export function App() { return null; }\n",
	);
	let u = t
		.apply_changes(&[PathBuf::from("src/util/index.ts")])
		.unwrap();

	assert_eq!(module_ids(&u), ["src/util/index.ts"]);
	assert!(u.styles.is_empty() && u.removed.is_empty());
}

/// 絶対パスを受け付け、CSS だけの変更は CSS だけ返す。
#[test]
fn absolute_paths_and_css_only_change() {
	let dir = app();
	let mut t = Compiler::new(dir.path(), "src/main.tsx");

	t.build_all().unwrap();
	write(&dir, "src/app.css", ".a { color: blue; }\n");
	let u = t.apply_changes(&[dir.path().join("src/app.css")]).unwrap();

	assert!(u.modules.is_empty(), "{:?}", module_ids(&u));
	assert_eq!(u.styles[0].css, ".a { color: blue; }\n");
}

/// 出力が同じなら何も返さない。
#[test]
fn unchanged_output_and_unrelated_files_send_nothing() {
	let dir = app();
	let mut t = Compiler::new(dir.path(), "src/main.tsx");

	t.build_all().unwrap();
	write(&dir, "notes.txt", "x");
	let u = t
		.apply_changes(&[
			PathBuf::from("src/util/index.ts"),
			PathBuf::from("notes.txt"),
		])
		.unwrap();

	assert!(u.modules.is_empty() && u.styles.is_empty() && u.removed.is_empty());
}

/// 追加は送り、参照されなくなったものは removed にする。
#[test]
fn added_and_no_longer_imported_files() {
	let dir = app();
	let mut t = Compiler::new(dir.path(), "src/main.tsx");

	t.build_all().unwrap();
	write(&dir, "src/Other.tsx", "export const label = \"o\";\n");
	write(
		&dir,
		"src/App.tsx",
		"import { label } from \"./Other\";\nexport const App = () => <text>{label}</text>;\n",
	);
	let u = t
		.apply_changes(&[PathBuf::from("src/Other.tsx"), PathBuf::from("src/App.tsx")])
		.unwrap();
	let mut ids = module_ids(&u);

	ids.sort();
	assert_eq!(ids, ["src/App.tsx", "src/Other.tsx"]);
	assert_eq!(u.removed, ["src/util/index.ts"]);
}

/// 構文エラーの位置を示し、直せば復旧する。
#[test]
fn syntax_error_reports_position_and_recovers() {
	let dir = app();
	let mut t = Compiler::new(dir.path(), "src/main.tsx");

	t.build_all().unwrap();
	write(
		&dir,
		"src/util/index.ts",
		"export const label = \"ok\";\nconst = 1;\n",
	);
	let err = t
		.apply_changes(&[PathBuf::from("src/util/index.ts")])
		.unwrap_err();

	assert_eq!(err.0[0].file, "src/util/index.ts");
	assert_eq!(err.0[0].line, Some(2));
	assert_eq!(err.0[0].column, Some(7));
	write(
		&dir,
		"src/util/index.ts",
		"export const label = \"fixed\";\n",
	);
	let u = t
		.apply_changes(&[PathBuf::from("src/util/index.ts")])
		.unwrap();

	assert_eq!(module_ids(&u), ["src/util/index.ts"]);
}

/// 失敗中の変更は、修正後にまとめて送る。
#[test]
fn a_change_made_during_a_failed_update_is_sent_after_the_fix() {
	let dir = app();
	let mut t = Compiler::new(dir.path(), "src/main.tsx");

	t.build_all().unwrap();
	write(&dir, "src/app.css", ".a { color: blue; }\n");
	write(&dir, "src/util/index.ts", "const = ;\n");
	t.apply_changes(&[
		PathBuf::from("src/app.css"),
		PathBuf::from("src/util/index.ts"),
	])
	.unwrap_err();
	write(
		&dir,
		"src/util/index.ts",
		"export const label = \"fixed\";\n",
	);
	let u = t
		.apply_changes(&[PathBuf::from("src/util/index.ts")])
		.unwrap();

	assert_eq!(u.styles[0].css, ".a { color: blue; }\n");
}

/// 無い import は、ファイルができるまでエラー。
#[test]
fn missing_import_is_an_error_until_the_file_appears() {
	let dir = project(&[("main.ts", "import { a } from \"./a\";\nconsole.log(a);\n")]);
	let mut t = Compiler::new(dir.path(), "main.ts");
	let err = t.build_all().unwrap_err();

	assert_eq!(
		(err.0[0].file.as_str(), err.0[0].line, err.0[0].column),
		("main.ts", Some(1), Some(19))
	);
	write(&dir, "a.ts", "export const a = 1;\n");
	// まだ何も送っていないので、全件が初回の update になる。
	let u = t.apply_changes(&[PathBuf::from("a.ts")]).unwrap();

	assert!(module_ids(&u).contains(&"main.ts") && module_ids(&u).contains(&"a.ts"));
}

/// 参照中のファイルを消すとエラー。
#[test]
fn deleting_an_imported_file_is_an_error() {
	let dir = app();
	let mut t = Compiler::new(dir.path(), "src/main.tsx");

	t.build_all().unwrap();
	fs::remove_file(dir.path().join("src/util/index.ts")).unwrap();
	let err = t
		.apply_changes(&[PathBuf::from("src/util/index.ts")])
		.unwrap_err();

	assert_eq!(err.0[0].file, "src/App.tsx");
}

/// 未対応の import と壊れた CSS を診断する。
#[test]
fn unsupported_imports_and_bad_css_are_diagnosed() {
	for (src, needle) in [
		("import x from \"left-pad\";\nx;\n", "left-pad"),
		("const m = import(path);\n", "dynamic import"),
		("import s from \"./a.css\";\ns;\n", ".module.css"),
		("import \"../outside\";\n", "outside"),
	] {
		let dir = project(&[("main.ts", src), ("a.css", ".a{}")]);
		let err = Compiler::new(dir.path(), "main.ts")
			.build_all()
			.unwrap_err();

		assert!(
			err.0[0].message.contains(needle),
			"{needle}: {}",
			err.0[0].message
		);
	}

	let dir = project(&[
		("main.ts", "import \"./a.css\";\n"),
		("a.css", ".a { color: red; }\n}}}{ ;"),
	]);
	let err = Compiler::new(dir.path(), "main.ts")
		.build_all()
		.unwrap_err();

	assert_eq!(err.0[0].file, "a.css");
	assert!(err.0[0].line.is_some());
}

/// 再接続用に最後の正常な全件を返す。
#[test]
fn snapshot_is_the_whole_last_good_state_for_a_reconnect() {
	let dir = app();
	let mut t = Compiler::new(dir.path(), "src/main.tsx");

	assert!(t.snapshot().is_none());
	let first = t.build_all().unwrap();

	assert_eq!(t.snapshot().unwrap(), first);
	write(&dir, "src/util/index.ts", "const = ;\n");
	t.apply_changes(&[PathBuf::from("src/util/index.ts")])
		.unwrap_err();
	assert_eq!(t.snapshot().unwrap(), first);
	assert_eq!(first.clone().into_update(3).rev, 3);
}

/// 解決先を奪う新規ファイルを反映する。
#[test]
fn a_new_file_that_takes_over_an_import_is_picked_up() {
	let dir = app();
	let mut t = Compiler::new(dir.path(), "src/main.tsx");

	t.build_all().unwrap();
	write(&dir, "src/util.ts", "export const label = \"file\";\n");
	let u = t.apply_changes(&[PathBuf::from("src/util.ts")]).unwrap();

	assert!(code(&u, "src/App.tsx").contains("__import(\"src/util.ts\")"));
	assert_eq!(u.removed, ["src/util/index.ts"]);
}

/// 他の規則より後の @import は、CSS として無効なので拒否する。
#[test]
fn late_css_import_is_rejected() {
	let dir = project(&[
		("main.ts", "import \"./a.css\";\n"),
		("a.css", ".a {}\n@import \"b.css\";\n"),
		("b.css", ".b {}\n"),
	]);
	let err = Compiler::new(dir.path(), "main.ts")
		.build_all()
		.unwrap_err();

	assert!(err.0[0].message.contains("@import"), "{err}");
}

/// enum などの実行時機能を変換する。
#[test]
fn typescript_runtime_features_compile() {
	let dir = project(&[(
		"main.ts",
		"enum E { A, B }\nclass C { constructor(private x: number) {} }\nnew C(E.B);\n",
	)]);
	let u = Compiler::new(dir.path(), "main.ts").build_all().unwrap();
	let main = code(&u, "main.ts");

	assert!(
		!main.contains("enum") && !main.contains("private") && main.contains("this.x = x"),
		"{main}"
	);
}

/// state とコンポーネントに安定したキーが付く。
#[test]
fn state_declarations_and_components_get_stable_keys() {
	let dir = project(&[(
		"src/App.tsx",
		"import { state, useState as use, View } from \"ruvo\";\nconst count = state(0);\nexport const Row = () => {\n  const [n] = use<number>(1,);\n  const s = state();\n  return <View>{n}{s.value}</View>;\n};\nfunction useOwn() { const inner = state(0); return inner; }\nexport default function App() { return <Row key={count.value} />; }\n",
	)]);
	let u = Compiler::new(dir.path(), "src/App.tsx")
		.build_all()
		.unwrap();
	let app = code(&u, "src/App.tsx");

	assert!(app.contains("(0, \"src/App.tsx#count\")"), "{app}");
	assert!(app.contains("(1, \"n\")"), "{app}");
	assert!(
		app.contains("(void 0, \"s\")") || app.contains("(undefined, \"s\")"),
		"{app}"
	);
	assert!(
		app.contains("const inner = (0, __m0.state)(0);") || app.contains(".state)(0);"),
		"{app}"
	);
	assert!(app.contains("Row.$$ruvo = \"src/App.tsx#Row\""), "{app}");
	assert!(app.contains("App.$$ruvo = \"src/App.tsx#App\""), "{app}");
	assert!(!app.contains("useOwn.$$ruvo"), "{app}");
}

/// entry の default export が表示される。
#[test]
fn the_default_export_of_the_entry_is_mounted() {
	for source in [
		"export default function App() { return null; }\n",
		"export default function () { return null; }\n",
		"export default () => null;\n",
		"const App = () => null;\nexport default App;\n",
		"function App() { return null; }\nexport { App as default };\n",
	] {
		let dir = project(&[("src/App.tsx", source)]);
		let u = Compiler::new(dir.path(), "src/App.tsx")
			.build_all()
			.unwrap();
		let app = code(&u, "src/App.tsx");

		assert!(
			app.contains("__ruvoStart)(") && app.contains("\"src/App.tsx\")"),
			"{source}: {app}"
		);
		assert!(app.contains("\"default\": () =>"), "{app}");
	}

	let dir = app();
	let u = Compiler::new(dir.path(), "src/main.tsx")
		.build_all()
		.unwrap();

	assert!(
		u.modules
			.iter()
			.all(|m| m.id.starts_with("ruvo") || !m.code.contains("__ruvoStart"))
	);
}

/// Engine が読む形式は ES モジュールではなく関数本体になる。
#[test]
fn modules_are_function_bodies() {
	let dir = project(&[
		(
			"src/App.tsx",
			"import d, { a as b } from \"./x\";\nimport * as ns from \"./x\";\nimport \"./side\";\nexport const c = b(1) + d + ns.a;\nexport { a } from \"./x\";\nexport * from \"./side\";\nexport default function App() { return { b }; }\n",
		),
		("src/x.ts", "export const a = 1;\nexport default 2;\n"),
		("src/side.ts", "export const s = 1;\n"),
	]);
	let u = Compiler::new(dir.path(), "src/App.tsx")
		.build_all()
		.unwrap();

	for m in &u.modules {
		assert!(
			!m.code.contains("\nimport ")
				&& !m.code.starts_with("import ")
				&& !m.code.contains("\nexport "),
			"{}",
			m.code
		);
	}

	let app = code(&u, "src/App.tsx");

	assert!(app.starts_with("__export({"), "{app}");
	assert!(
		app.contains("__import(\"src/x.ts\")") && app.contains("(0, __m0.a)(1)"),
		"{app}"
	);
	assert!(app.contains("__exportStar("), "{app}");
}

/// 直下の await と import.meta は診断する。
#[test]
fn top_level_await_and_import_meta_are_diagnosed() {
	for (src, needle) in [
		("await 1;\n", "await"),
		("const u = import.meta.url;\n", "import.meta"),
	] {
		let dir = project(&[("main.ts", src)]);
		let err = Compiler::new(dir.path(), "main.ts")
			.build_all()
			.unwrap_err();

		assert!(err.0[0].message.contains(needle), "{err}");
	}
}

/// symlink を import していても、実体の変更通知で読み直す。
#[cfg(unix)]
#[test]
fn a_change_to_the_target_of_a_symlinked_import_is_picked_up() {
	let dir = project(&[
		(
			"main.ts",
			"import { a } from \"./alias\";\nconsole.log(a);\n",
		),
		("actual.ts", "export const a = 1;\n"),
	]);

	std::os::unix::fs::symlink("actual.ts", dir.path().join("alias.ts")).unwrap();
	let mut t = Compiler::new(dir.path(), "main.ts");

	t.build_all().unwrap();

	for (reported, value) in [("actual.ts", "2"), ("alias.ts", "3")] {
		write(&dir, "actual.ts", &format!("export const a = {value};\n"));
		let u = t.apply_changes(&[PathBuf::from(reported)]).unwrap();

		assert!(code(&u, "alias.ts").contains(value), "{reported}");
	}
}

/// `*.module.css` のクラス名はファイルごとに別名になり、対応表を import できる。
#[test]
fn css_modules_scope_class_names() {
	let css = "/* .note */\n.title, .a.b-c:hover { color: red; width: 1.5px; }\n@media (max-width: 10px) {\n  .title { content: \".x\"; }\n}\n";
	let dir = project(&[
		(
			"main.ts",
			"import s from \"./A.module.css\";\nimport \"./B.module.css\";\nconsole.log(s.title);\n",
		),
		("A.module.css", css),
		("B.module.css", ".title {}\n"),
	]);
	let mut t = Compiler::new(dir.path(), "main.ts");
	let u = t.build_all().unwrap();
	let style = |id: &str| u.styles.iter().find(|s| s.id == id).unwrap().css.clone();
	let a = style("A.module.css");
	let title = a
		.split(".title_")
		.nth(1)
		.unwrap()
		.split(',')
		.next()
		.unwrap()
		.to_string();

	assert_eq!(title.len(), 8, "{a}");
	let expected = css
		.replace("\n.title,", &format!("\n.title_{title},"))
		.replace(".a.b-c:hover", &format!(".a_{title}.b-c_{title}:hover"))
		.replace("  .title {", &format!("  .title_{title} {{"));

	assert_eq!(a, expected);
	assert!(!style("B.module.css").contains(&title));
	let module = code(&u, "A.module.css");

	for name in ["title", "a", "b-c"] {
		assert!(module.contains(&format!("\"{name}_{title}\"")), "{module}");
	}

	assert!(
		!module.contains("note") && !module.contains("\"x_"),
		"{module}"
	);
	assert!(code(&u, "main.ts").contains("__import(\"A.module.css\")"));

	// クラス名が同じままなら、JavaScript は送り直さない。
	write(&dir, "A.module.css", &css.replace("red", "blue"));
	let u = t.apply_changes(&[PathBuf::from("A.module.css")]).unwrap();

	assert!(u.modules.is_empty(), "{:?}", module_ids(&u));
	assert_eq!(u.styles.len(), 2);
	// クラスが増えれば対応表も送る。
	write(&dir, "A.module.css", ".title {}\n.added {}\n");
	let u = t.apply_changes(&[PathBuf::from("A.module.css")]).unwrap();

	assert_eq!(module_ids(&u), ["A.module.css"]);
	// 参照をやめたら removed には 1 回だけ出る。
	write(&dir, "main.ts", "export {};\n");
	let u = t.apply_changes(&[PathBuf::from("main.ts")]).unwrap();

	assert_eq!(u.removed, ["A.module.css", "B.module.css"]);
}

/// 名前付き import は黙って undefined になるので診断する。
#[test]
fn named_imports_from_css_modules_are_rejected() {
	let dir = project(&[
		(
			"main.ts",
			"import { title } from \"./A.module.css\";\ntitle;\n",
		),
		("A.module.css", ".title {}\n"),
	]);
	let err = Compiler::new(dir.path(), "main.ts")
		.build_all()
		.unwrap_err();

	assert!(err.0[0].message.contains("default"), "{err}");
}

/// update の styles は空か、現在の全スタイルを順番どおりに並べたもの。
#[test]
fn styles_are_sent_as_the_whole_ordered_list() {
	let dir = project(&[
		("main.ts", "import \"./a.css\";\nimport \"./b.css\";\n"),
		("a.css", ".x { color: red; }\n"),
		("b.css", ".x { color: blue; }\n"),
	]);
	let mut t = Compiler::new(dir.path(), "main.ts");

	t.build_all().unwrap();
	let ids = |u: &UpdateSet| u.styles.iter().map(|s| s.id.clone()).collect::<Vec<_>>();
	let mut change = |path: &str, body: &str| {
		write(&dir, path, body);
		t.apply_changes(&[PathBuf::from(path)]).unwrap()
	};

	// 1 つの変更でも全部を送る。
	assert_eq!(
		ids(&change("b.css", ".x { color: green; }\n")),
		["a.css", "b.css"]
	);
	// 順序だけの変更も届く。
	let u = change("main.ts", "import \"./b.css\";\nimport \"./a.css\";\n");

	assert_eq!(ids(&u), ["b.css", "a.css"]);
	// 外すだけなら removed で足りる。
	let u = change("main.ts", "import \"./a.css\";\n");

	assert!(u.styles.is_empty(), "{:?}", ids(&u));
	assert_eq!(u.removed, ["b.css"]);
}

/// エスケープを含むクラス名は、名前を復号して公開し、表記は保って別名にする。
#[test]
fn escaped_class_names_in_css_modules() {
	let dir = project(&[
		("main.ts", "import s from \"./A.module.css\";\ns;\n"),
		("A.module.css", ".foo\\-bar {} .a\\:b {} .\\31 x {}\n"),
	]);
	let u = Compiler::new(dir.path(), "main.ts").build_all().unwrap();
	let module = code(&u, "A.module.css");
	let css = &u.styles[0].css;

	for name in ["foo-bar", "a:b", "1x"] {
		assert!(
			module.contains(&format!("\"{name}\": () =>"))
				|| module.contains(&format!("\"{name}\": \"{name}_")),
			"{module}"
		);
	}

	assert!(
		css.starts_with(".foo\\-bar_") && css.contains(".a\\:b_") && css.contains(".\\31 x_"),
		"{css}"
	);
}

/// 依存先の無名の default コンポーネントにも識別子を付ける。
#[test]
fn anonymous_default_components_in_imported_modules_are_tagged() {
	let dir = project(&[
		(
			"main.ts",
			"import A from \"./A\";\nimport b from \"./b\";\n[A, b];\n",
		),
		("A.ts", "export default () => null;\n"),
		("b.ts", "export default { n: 1 };\n"),
	]);
	let u = Compiler::new(dir.path(), "main.ts").build_all().unwrap();

	assert!(
		code(&u, "A.ts").contains("$$ruvo = \"A.ts#__ruvoApp\""),
		"{}",
		code(&u, "A.ts")
	);
	assert!(!code(&u, "b.ts").contains("$$ruvo"));
}

/// entry が default を再エクスポートするだけでも起動する。
#[test]
fn a_forwarded_default_export_of_the_entry_is_mounted() {
	for source in [
		"export { default } from \"./A\";\n",
		"export { App as default } from \"./A\";\n",
	] {
		let dir = project(&[
			("src/App.tsx", source),
			(
				"src/A.tsx",
				"export function App() { return null; }\nexport default App;\n",
			),
		]);
		let u = Compiler::new(dir.path(), "src/App.tsx")
			.build_all()
			.unwrap();
		let app = code(&u, "src/App.tsx");

		assert!(app.contains("__ruvoStart)("), "{source}: {app}");
	}
}

/// JSON は default export を持つモジュールになり、変更すればそれだけを送る。
#[test]
fn json_files_are_modules() {
	let dir = project(&[
		(
			"main.ts",
			"import data from \"./data.json\";\nconsole.log(data);\n",
		),
		(
			"data.json",
			"\u{feff}{ \"__proto__\": 1, \"a\": \"x\\ny\" }\n",
		),
	]);
	let mut compiler = Compiler::new(dir.path(), "main.ts");
	let all = compiler.build_all().unwrap();
	let json = code(&all, "data.json");

	assert!(
		json.contains("__export") && json.contains("JSON.parse("),
		"{json}"
	);
	assert!(!json.contains('\u{feff}'), "{json}");

	write(&dir, "data.json", "[1, 2]");
	let changed = compiler.apply_changes(&["data.json".into()]).unwrap();

	assert_eq!(module_ids(&changed), ["data.json"]);
}

/// 壊れた JSON は位置付きの診断になる。
#[test]
fn invalid_json_is_reported_with_its_position() {
	let dir = project(&[
		("main.ts", "import data from \"./data.json\";\ndata;\n"),
		("data.json", "{\n  \"a\": ,\n}\n"),
	]);
	let err = Compiler::new(dir.path(), "main.ts")
		.build_all()
		.unwrap_err();

	assert_eq!(err.0[0].file, "data.json");
	assert_eq!(err.0[0].line, Some(2), "{err}");
}

/// 名前付き import は実行時に undefined になるので、ビルドで知らせる。
#[test]
fn named_imports_from_json_are_rejected() {
	let dir = project(&[
		("main.ts", "import { a } from \"./data.json\";\na;\n"),
		("data.json", "{ \"a\": 1 }"),
	]);
	let err = Compiler::new(dir.path(), "main.ts")
		.build_all()
		.unwrap_err();

	assert!(err.0[0].message.contains("default"), "{err}");
}

/// id の順に並んだスタイル。
fn style_ids(u: &UpdateSet) -> Vec<&str> {
	u.styles.iter().map(|s| s.id.as_str()).collect()
}

/// `@import` した CSS は import 元より先に並び、`@import` 文は送らない。
#[test]
fn css_imports_are_followed_and_removed() {
	let dir = project(&[
		("main.ts", "import \"./styles/app.css\";\n"),
		(
			"styles/app.css",
			"@charset \"utf-8\";\n/* @import \"./no.css\"; */\n@import \"base.css\";\n@IMPORT url(./theme/a;b.css);\n.app { color: red; }\n",
		),
		(
			"styles/base.css",
			"@import url('./theme/a;b.css');\n.base {}\n",
		),
		(
			"styles/theme/a;b.css",
			"@import \"../app.css\";\n.theme {}\n",
		),
	]);
	let mut compiler = Compiler::new(dir.path(), "main.ts");
	let all = compiler.build_all().unwrap();

	assert_eq!(
		style_ids(&all),
		["styles/theme/a;b.css", "styles/base.css", "styles/app.css"]
	);
	let app = &all.styles[2].css;

	assert!(!app.to_lowercase().contains("@import url"), "{app}");
	assert!(!app.contains("\"base.css\""), "{app}");
	// 行番号は変わらない。
	assert_eq!(app.lines().nth(4), Some(".app { color: red; }"), "{app}");

	write(&dir, "styles/base.css", ".base { color: blue; }\n");
	let changed = compiler.apply_changes(&["styles/base.css".into()]).unwrap();

	assert_eq!(style_ids(&changed).len(), 3);
}

/// 使えない `@import` は、書いた場所を示して知らせる。
#[test]
fn unsupported_css_imports_are_reported() {
	for (rule, word) in [
		("@import \"./gone.css\";", "cannot find"),
		("@import \"./b.css\" layer(x;", "conditions"),
		("@import \"https://example.com/x.css\";", "local"),
		("@import \"./main.ts\";", "CSS"),
	] {
		let dir = project(&[
			("main.ts", "import \"./a.css\";\n"),
			("a.css", &format!("\n{rule}\n")),
			("b.css", ".b {}\n"),
			("A.module.css", ".c {}\n"),
		]);
		let err = Compiler::new(dir.path(), "main.ts")
			.build_all()
			.unwrap_err();

		assert_eq!(
			(err.0[0].file.as_str(), err.0[0].line),
			("a.css", Some(2)),
			"{err}"
		);
		assert!(err.0[0].message.contains(word), "{rule}: {err}");
	}
}

/// `@import` の条件は、読み込んだ CSS とその先の CSS を囲むブロックになる。
#[test]
fn css_import_conditions_wrap_the_imported_files() {
	let dir = project(&[
		("main.ts", "import \"./a.css\";\nimport \"./b.css\";\n"),
		(
			"a.css",
			"@layer low, high;\n@import \"b.css\" layer(low) supports(display: grid) (min-width: 400px);\n@import \"A.module.css\" print;\n.a {}\n",
		),
		("b.css", "@import \"c.css\" screen;\n.b {}\n"),
		("c.css", ".c {}\n"),
		("A.module.css", ".m {}\n"),
	]);
	let all = Compiler::new(dir.path(), "main.ts").build_all().unwrap();
	let css: Vec<&str> = all.styles.iter().map(|style| style.css.trim()).collect();
	let outer = "@media (min-width: 400px) {@supports (display: grid) {@layer low {";

	assert_eq!(css[0], "@layer low, high;");
	assert_eq!(
		css[1],
		format!("{outer}@media screen {{.c {{}}\n\n}}\n}}\n}}\n}}")
	);
	assert!(
		css[2].starts_with(&format!("{outer}\n.b {{}}")),
		"{}",
		css[2]
	);
	assert!(css[3].starts_with("@media print {.m"), "{}", css[3]);
	assert!(css[4].ends_with(".a {}"), "{}", css[4]);
	// 条件なしでも読み込めば、別のスタイルとして残る。
	assert_eq!(css[6], ".b {}");
	assert_eq!(all.styles[6].id, "b.css");
}

/// npm パッケージは package.json の exports、module、main の順に入口を選ぶ。
#[test]
fn npm_packages_are_resolved_from_node_modules() {
	let dir = project(&[
		(
			"src/main.ts",
			"import a from \"plain\";\nimport { b } from \"@scope/exp\";\nimport c from \"@scope/exp/feature/c\";\nimport d from \"legacy\";\nimport e from \"plain/extra\";\na; b; c; d; e;\n",
		),
		(
			"node_modules/plain/package.json",
			"{ \"main\": \"./lib/main\" }",
		),
		("node_modules/plain/lib/main.js", "export default 1;\n"),
		("node_modules/plain/extra.js", "export default 5;\n"),
		(
			"node_modules/@scope/exp/package.json",
			"{ \"main\": \"./no.js\", \"exports\": { \".\": { \"types\": \"./no.d.ts\", \"require\": \"./no.cjs\", \"import\": { \"default\": \"./esm.mjs\" }, \"default\": \"./no.js\" }, \"./feature/*\": \"./features/*.js\" } }",
		),
		(
			"node_modules/@scope/exp/esm.mjs",
			"export { b } from \"inner\";\n",
		),
		(
			"node_modules/@scope/exp/features/c.js",
			"export default 3;\n",
		),
		("node_modules/inner/index.js", "export const b = 2;\n"),
		(
			"node_modules/legacy/package.json",
			"{ \"module\": \"es.js\", \"main\": \"cjs.js\" }",
		),
		("node_modules/legacy/es.js", "export default 4;\n"),
	]);
	let all = Compiler::new(dir.path(), "src/main.ts")
		.build_all()
		.unwrap();

	for id in [
		"node_modules/plain/lib/main.js",
		"node_modules/plain/extra.js",
		"node_modules/@scope/exp/esm.mjs",
		"node_modules/@scope/exp/features/c.js",
		"node_modules/inner/index.js",
		"node_modules/legacy/es.js",
	] {
		assert!(
			module_ids(&all).contains(&id),
			"{id}: {:?}",
			module_ids(&all)
		);
	}
}

/// 読めないパッケージは理由を示す。
#[test]
fn unusable_npm_packages_are_reported() {
	for (specifier, word) in [
		("missing", "cannot find"),
		("cjs", "CommonJS"),
		("closed/private", "exports"),
		("../../outside", "outside"),
	] {
		let dir = project(&[
			("main.ts", &format!("import x from \"{specifier}\";\nx;\n")),
			(
				"node_modules/cjs/index.js",
				"module.exports = require(\"./a\");\n",
			),
			(
				"node_modules/closed/package.json",
				"{ \"exports\": \"./index.js\" }",
			),
			("node_modules/closed/index.js", "export default 1;\n"),
			("node_modules/closed/private.js", "export default 1;\n"),
		]);
		let err = Compiler::new(dir.path(), "main.ts")
			.build_all()
			.unwrap_err();

		assert!(err.0[0].message.contains(word), "{specifier}: {err}");
	}
}

/// 画像とフォントは、id を表す文字列のモジュールと、中身の asset になる。
#[test]
fn assets_are_sent_with_their_bytes() {
	let dir = project(&[
		(
			"main.ts",
			"import logo from \"./Logo.PNG\";\nimport font from \"./a.ttf\";\nlogo; font;\n",
		),
		("Logo.PNG", "one"),
		("a.ttf", "font"),
	]);
	let mut compiler = Compiler::new(dir.path(), "main.ts");
	let all = compiler.build_all().unwrap();

	assert!(code(&all, "Logo.PNG").contains("\"ruvo-asset:Logo.PNG\""));
	let ids: Vec<&str> = all.assets.iter().map(|a| a.id.as_str()).collect();

	assert_eq!(ids, ["Logo.PNG", "a.ttf"]);
	assert_eq!(all.assets[0].data, b"one");
	assert_eq!(compiler.snapshot().unwrap().assets.len(), 2);

	// 中身だけの変更では、その asset だけを送る。
	write(&dir, "Logo.PNG", "two");
	let changed = compiler.apply_changes(&["Logo.PNG".into()]).unwrap();

	assert_eq!(changed.assets.len(), 1);
	assert_eq!(changed.assets[0].data, b"two");
	assert!(changed.modules.is_empty() && changed.removed.is_empty());
	assert_eq!(changed.into_update(2).assets.len(), 1);

	write(&dir, "main.ts", "import logo from \"./Logo.PNG\";\nlogo;\n");
	let removed = compiler.apply_changes(&["main.ts".into()]).unwrap();

	assert_eq!(removed.removed, ["a.ttf"]);
	assert!(removed.assets.is_empty());
}

/// 複数の書体をまとめた TTC も、ほかのフォントと同じく asset として送る。
#[test]
fn font_collections_are_assets() {
	let dir = project(&[
		("main.ts", "import fonts from \"./Sans.TTC\";\nfonts;\n"),
		("Sans.TTC", "ttcf"),
	]);
	let all = Compiler::new(dir.path(), "main.ts").build_all().unwrap();

	assert!(code(&all, "Sans.TTC").contains("\"ruvo-asset:Sans.TTC\""));
	assert_eq!(all.assets.len(), 1);
	assert_eq!(all.assets[0].data, b"ttcf");
}

/// asset の名前付き import と、大きすぎるファイルは知らせる。
#[test]
fn unusable_assets_are_reported() {
	let dir = project(&[
		("main.ts", "import { width } from \"./a.png\";\nwidth;\n"),
		("a.png", "x"),
	]);
	let err = Compiler::new(dir.path(), "main.ts")
		.build_all()
		.unwrap_err();

	assert!(err.0[0].message.contains("default"), "{err}");

	write(&dir, "main.ts", "import a from \"./a.png\";\na;\n");
	let big = fs::File::create(dir.path().join("a.png")).unwrap();

	big.set_len(8 * 1024 * 1024 + 1).unwrap();
	let err = Compiler::new(dir.path(), "main.ts")
		.build_all()
		.unwrap_err();

	assert!(err.0[0].message.contains("8 MiB"), "{err}");
}

/// どのホストの JavaScript でも動くとは限らない構文は、実行時ではなく変換時に知らせる。
#[test]
fn accessor_fields_and_using_declarations_are_diagnosed() {
	for (source, needle, line) in [
		(
			"export class A {\n\taccessor n = 1;\n}\n",
			"accessor fields",
			2,
		),
		(
			"export function f(r: any) {\n\tusing x = r;\n\treturn x;\n}\n",
			"using declarations",
			2,
		),
		(
			"export async function f(r: any) {\n\n\tawait using x = r;\n\treturn x;\n}\n",
			"using declarations",
			3,
		),
		(
			"export function f(r: any) {\n\tfor (using x of r) {\n\t\tx.go();\n\t}\n}\n",
			"using declarations",
			2,
		),
	] {
		let dir = project(&[("main.ts", source)]);
		let error = Compiler::new(dir.path(), "main.ts")
			.build_all()
			.unwrap_err();

		assert_eq!(error.0.len(), 1, "{error}");
		assert!(error.0[0].message.contains(needle), "{error}");
		assert_eq!(error.0[0].line, Some(line), "{error}");
	}

	// 値を作らない宣言は、変換で消えるので使える。
	let dir = project(&[(
		"main.ts",
		"export abstract class A {\n\tabstract accessor n: number;\n}\nexport const using = 1;\n",
	)]);

	Compiler::new(dir.path(), "main.ts").build_all().unwrap();
}

/// `fonts/` のフォントは import しなくても入り、足すと差分に含まれる。WOFF は知らせる。
#[test]
fn fonts_folder_is_bundled_without_import() {
	let dir = project(&[("main.ts", "export {};\n"), ("fonts/a.ttf", "x")]);
	let mut compiler = Compiler::new(dir.path(), "main.ts");
	let first = compiler.build_all().unwrap();

	assert_eq!(first.assets[0].id, "fonts/a.ttf");

	write(&dir, "fonts/sub/b.OTF", "y");
	let update = compiler.apply_changes(&["fonts/sub/b.OTF".into()]).unwrap();

	assert_eq!(update.assets.len(), 1);
	assert_eq!(update.assets[0].id, "fonts/sub/b.OTF");

	write(&dir, "fonts/c.woff2", "z");
	let err = compiler
		.apply_changes(&["fonts/c.woff2".into()])
		.unwrap_err();

	assert!(err.0[0].message.contains("WOFF"), "{err}");
}
