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
