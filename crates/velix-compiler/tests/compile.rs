use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;
use velix_compiler::{Compiler, UpdateSet};

fn project(files: &[(&str, &str)]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (path, body) in files {
        write(&dir, path, body);
    }
    dir
}

fn write(dir: &TempDir, path: &str, body: &str) {
    let full = dir.path().join(path);
    fs::create_dir_all(full.parent().unwrap()).unwrap();
    fs::write(full, body).unwrap();
}

fn module_ids(u: &UpdateSet) -> Vec<&str> {
    u.modules.iter().map(|m| m.id.as_str()).collect()
}

fn code<'a>(u: &'a UpdateSet, id: &str) -> &'a str {
    &u.modules
        .iter()
        .find(|m| m.id == id)
        .unwrap_or_else(|| panic!("no module {id}"))
        .code
}

fn app() -> TempDir {
    project(&[
        (
            "src/main.tsx",
            "import { render } from \"velix\";\nimport { App } from \"./App\";\nimport \"./app.css\";\nrender(<App />);\n",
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

#[test]
fn first_build_sends_reachable_modules_styles_and_sdk() {
    let dir = app();
    let mut t = Compiler::new(dir.path(), "src/main.tsx");
    let u = t.build_all().unwrap();
    assert_eq!(u.entry, "src/main.tsx");
    let mut ids = module_ids(&u);
    ids.sort();
    assert_eq!(
        ids,
        [
            "src/App.tsx",
            "src/main.tsx",
            "src/util/index.ts",
            "velix",
            "velix/jsx-runtime"
        ]
    );
    assert_eq!(u.styles.len(), 1);
    assert_eq!(u.styles[0].id, "src/app.css");
    assert_eq!(u.styles[0].css, ".a { color: red; }\n");
    assert!(u.removed.is_empty());
}

#[test]
fn strips_types_compiles_jsx_and_resolves_imports_to_ids() {
    let dir = app();
    let u = Compiler::new(dir.path(), "src/main.tsx")
        .build_all()
        .unwrap();
    let main = code(&u, "src/main.tsx");
    assert!(main.contains("from \"src/App.tsx\""), "{main}");
    assert!(main.contains("from \"velix/jsx-runtime\""), "{main}");
    assert!(!main.contains("app.css"), "{main}");
    assert!(!main.contains("<App"), "{main}");
    let app = code(&u, "src/App.tsx");
    assert!(app.contains("from \"src/util/index.ts\""), "{app}");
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
        main.contains("from \"a.ts\"") && main.contains("from \"b.js\""),
        "{main}"
    );
    assert!(
        !main.contains("types") && !main.contains("missing"),
        "{main}"
    );
    assert!(!module_ids(&u).contains(&"types.ts"));
}

#[test]
fn only_the_changed_module_is_sent() {
    let dir = app();
    let mut t = Compiler::new(dir.path(), "src/main.tsx");
    t.build_all().unwrap();
    write(&dir, "src/util/index.ts", "export const label = \"bye\";\n");
    // Changed on disk but not reported: must not be re-read.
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
    // Nothing was ever sent, so this is the full first update.
    let u = t.apply_changes(&[PathBuf::from("a.ts")]).unwrap();
    assert!(module_ids(&u).contains(&"main.ts") && module_ids(&u).contains(&"a.ts"));
}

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

#[test]
fn unsupported_imports_and_bad_css_are_diagnosed() {
    for (src, needle) in [
        ("import x from \"react\";\nx;\n", "react"),
        ("const m = import(\"./main\");\n", "dynamic import"),
        ("import s from \"./a.css\";\ns;\n", "CSS modules"),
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

#[test]
fn a_new_file_that_takes_over_an_import_is_picked_up() {
    let dir = app();
    let mut t = Compiler::new(dir.path(), "src/main.tsx");
    t.build_all().unwrap();
    write(&dir, "src/util.ts", "export const label = \"file\";\n");
    let u = t.apply_changes(&[PathBuf::from("src/util.ts")]).unwrap();
    assert!(code(&u, "src/App.tsx").contains("from \"src/util.ts\""));
    assert_eq!(u.removed, ["src/util/index.ts"]);
}

#[test]
fn css_import_rule_is_rejected() {
    let dir = project(&[
        ("main.ts", "import \"./a.css\";\n"),
        ("a.css", "@import \"b.css\";\n"),
    ]);
    let err = Compiler::new(dir.path(), "main.ts")
        .build_all()
        .unwrap_err();
    assert!(err.0[0].message.contains("@import"), "{err}");
}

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

#[test]
fn state_declarations_and_components_get_stable_keys() {
    let dir = project(&[(
        "src/App.tsx",
        "import { state, useState as use, View } from \"velix\";\nconst count = state(0);\nexport const Row = () => {\n  const [n] = use<number>(1,);\n  const s = state();\n  return <View>{n}{s.value}</View>;\n};\nfunction useOwn() { const inner = state(0); return inner; }\nexport default function App() { return <Row key={count.value} />; }\n",
    )]);
    let u = Compiler::new(dir.path(), "src/App.tsx")
        .build_all()
        .unwrap();
    let app = code(&u, "src/App.tsx");
    assert!(app.contains("state(0, \"src/App.tsx#count\")"), "{app}");
    assert!(app.contains("use(1, \"n\")"), "{app}");
    assert!(
        app.contains("state(void 0, \"s\")") || app.contains("state(undefined, \"s\")"),
        "{app}"
    );
    assert!(app.contains("const inner = state(0);"), "{app}");
    assert!(app.contains("Row.$$velix = \"src/App.tsx#Row\""), "{app}");
    assert!(app.contains("App.$$velix = \"src/App.tsx#App\""), "{app}");
    assert!(!app.contains("useOwn.$$velix"), "{app}");
}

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
            app.contains("__velixStart(") && app.contains("\"src/App.tsx\")"),
            "{source}: {app}"
        );
        assert!(app.contains("export"), "{app}");
    }
    let dir = app();
    let u = Compiler::new(dir.path(), "src/main.tsx")
        .build_all()
        .unwrap();
    assert!(
        u.modules
            .iter()
            .all(|m| m.id == "velix" || !m.code.contains("__velixStart"))
    );
}
