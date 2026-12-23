//! コンパイラがアプリのディレクトリを越えてファイルを取り込まないことを検査する。

use std::fs;

use velix_compiler::Compiler;

/// 絶対パス、上位への移動、CSS をエントリとして受理しない。
#[test]
fn entry_must_be_a_local_script() {
	let tmp = tempfile::tempdir().unwrap();
	let root = tmp.path().join("app");

	fs::create_dir(&root).unwrap();
	let other = tmp.path().join("other.ts");

	fs::write(&other, "export const value = 1;").unwrap();
	fs::write(root.join("style.css"), ".a {}").unwrap();

	for entry in ["../other.ts", other.to_str().unwrap(), "style.css"] {
		assert!(Compiler::new(&root, entry).build_all().is_err(), "{entry}");
	}
}

/// 通常ファイルが外部リンクに置き換わっても直前の更新が壊れず、修正で復旧する。
#[cfg(unix)]
#[test]
fn rejects_external_symlink_after_success() {
	use std::os::unix::fs::symlink;

	let tmp = tempfile::tempdir().unwrap();
	let root = tmp.path().join("app");

	fs::create_dir(&root).unwrap();
	fs::write(root.join("app.ts"), "import './theme.css';").unwrap();
	let css = root.join("theme.css");

	fs::write(&css, ".a {}").unwrap();
	let mut compiler = Compiler::new(&root, "app.ts");
	let before = compiler.build_all().unwrap();
	let outside = tmp.path().join("outside.css");

	fs::write(&outside, ".outside {}").unwrap();
	fs::remove_file(&css).unwrap();
	symlink(&outside, &css).unwrap();
	assert!(compiler.apply_changes(std::slice::from_ref(&css)).is_err());
	assert_eq!(compiler.snapshot().unwrap(), before);
	fs::remove_file(&css).unwrap();
	fs::write(&css, ".b {}").unwrap();
	assert_eq!(
		compiler.apply_changes(&[css]).unwrap().styles[0].css,
		".b {}"
	);
}

/// SDK への参照が変わらなければ、初回と再接続だけが SDK を含む。
#[test]
fn unchanged_sdk_is_sent_only_with_full_updates() {
	let tmp = tempfile::tempdir().unwrap();
	let entry = "app.ts";
	let path = tmp.path().join(entry);

	fs::write(
		&path,
		r#"import { state } from "velix"; export const count = state(1);"#,
	)
	.unwrap();
	let mut compiler = Compiler::new(tmp.path(), entry);
	let all = compiler.apply_changes(&[]).unwrap();

	assert_eq!(all, Compiler::new(tmp.path(), entry).build_all().unwrap());
	assert!(all.modules.iter().any(|m| m.id == "velix/core"));
	assert!(!all.modules.iter().any(|m| m.id == "velix/animation"));
	assert!(all.modules.iter().any(|m| m.id == "velix/state"));
	assert!(!all.modules.iter().any(|m| m.id == "velix/router"));
	fs::write(
		&path,
		r#"import { state } from "velix"; export const count = state(2);"#,
	)
	.unwrap();
	let changes = compiler.apply_changes(&[path]).unwrap();

	assert_eq!(changes.modules.len(), 1);
	assert_eq!(changes.modules[0].id, entry);
	let snapshot = compiler.snapshot().unwrap();

	assert_eq!(
		snapshot,
		Compiler::new(tmp.path(), entry).build_all().unwrap()
	);
	assert!(compiler.apply_changes(&[]).unwrap().is_empty());
}

/// import を後から加えたり外したりした時、SDK 内の間接的な依存も一緒に送る。
#[test]
fn optional_sdk_follows_added_and_removed_imports() {
	let tmp = tempfile::tempdir().unwrap();
	let entry = "app.ts";
	let path = tmp.path().join(entry);
	let direct = "export const value = 1;";

	fs::write(&path, direct).unwrap();
	let mut compiler = Compiler::new(tmp.path(), entry);
	let plain = compiler.build_all().unwrap();

	assert_eq!(plain.modules.len(), 1);
	let indirect = r#"import { state } from "velix/state"; export const value = state(1);"#;

	fs::write(&path, indirect).unwrap();
	let added = compiler.apply_changes(std::slice::from_ref(&path)).unwrap();
	let ids: Vec<_> = added.modules.iter().map(|m| &*m.id).collect();

	assert!(ids.contains(&"velix/state"));
	assert!(ids.contains(&"velix/reactive"));
	assert!(!ids.contains(&"velix/animation"));
	assert_eq!(compiler.snapshot().unwrap(), added);
	fs::write(&path, direct).unwrap();
	let removed = compiler.apply_changes(&[path]).unwrap();

	assert!(removed.removed.iter().any(|id| id == "velix/state"));
	assert!(removed.removed.iter().any(|id| id == "velix/reactive"));
	assert_eq!(removed.removed.len() + 1, ids.len());
	assert_eq!(compiler.snapshot().unwrap(), plain);
}

/// パッケージ定義と公開ファイルは、対象のプロジェクトとパッケージ内に限定する。
#[cfg(unix)]
#[test]
fn validates_package_locations() {
	use std::os::unix::fs::symlink;

	let tmp = tempfile::tempdir().unwrap();
	let root = tmp.path().join("app");
	let package = root.join("node_modules/ui");
	let neighbour = root.join("node_modules/ui-extra");

	fs::create_dir_all(&package).unwrap();
	fs::create_dir_all(&neighbour).unwrap();
	fs::write(root.join("app.ts"), "import 'ui';").unwrap();
	fs::write(package.join("index.js"), "export const x = 1;").unwrap();
	fs::write(neighbour.join("index.js"), "export const x = 2;").unwrap();
	let outside = tmp.path().join("package.json");

	fs::write(&outside, r#"{"main":"index.js"}"#).unwrap();
	let manifest = package.join("package.json");

	symlink(&outside, &manifest).unwrap();
	let mut compiler = Compiler::new(&root, "app.ts");

	assert!(compiler.build_all().is_err());
	fs::remove_file(&manifest).unwrap();
	fs::write(&manifest, r#"{"main":"../ui-extra/index.js"}"#).unwrap();
	assert!(compiler.build_all().is_err());
	fs::write(&manifest, r#"{"main":"./index.js"}"#).unwrap();
	assert!(compiler.build_all().is_ok());
}
