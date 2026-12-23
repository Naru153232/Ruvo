//! APK の組み立てを担当する。
//!
//! 主な機能
//! - Java のコンパイルと dex への変換
//! - マニフェスト、dex、共有ライブラリのまとめ
//! - 16 KB の整列と、開発用の署名

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{fs, process};

use crate::{Abi, AndroidSdk, MIN_SDK, PackageError, elf, keystore, tool};

/// APK に入れる共有ライブラリ。
#[derive(Debug, Clone, Copy)]
pub struct NativeLibrary<'a> {
	pub abi: Abi,
	pub path: &'a Path,
}

/// APK の材料と出力先。
#[derive(Debug, Clone, Copy)]
pub struct ApkInputs<'a> {
	/// `AndroidManifest.xml` と `java/` のある場所。普段は `crates/velix-shell-android`。
	pub shell: &'a Path,
	/// CPU の種類ごとに1つ。
	pub libraries: &'a [NativeLibrary<'a>],
	/// 作る APK の場所。途中で失敗した場合、前のファイルは変わらない。
	pub output: &'a Path,
}

impl AndroidSdk {
	/// APK を作って署名する。
	pub fn package(&self, inputs: &ApkInputs) -> Result<(), PackageError> {
		for library in inputs.libraries {
			let bytes = fs::read(library.path).map_err(PackageError::io(library.path))?;
			elf::check(&bytes, library.abi).map_err(|reason| PackageError::Library {
				path: library.path.to_owned(),
				reason,
			})?;
		}
		// 完成後に rename で移せるよう、出力先と同じ場所で作業する。
		let mut name = inputs.output.as_os_str().to_owned();
		name.push(format!(".{}.tmp", process::id()));
		let work = PathBuf::from(name);
		let _ = fs::remove_dir_all(&work);
		fs::create_dir_all(work.join("contents")).map_err(PackageError::io(&work))?;
		let result = self.assemble(inputs, &work).and_then(|apk| {
			fs::rename(&apk, inputs.output).map_err(PackageError::io(inputs.output))
		});
		let _ = fs::remove_dir_all(&work);
		result
	}

	/// 作業用の場所で APK を作り、その場所を返す。
	fn assemble(&self, inputs: &ApkInputs, work: &Path) -> Result<PathBuf, PackageError> {
		let contents = work.join("contents");
		self.compile_java(&inputs.shell.join("java"), work, &contents)?;
		for library in inputs.libraries {
			let folder = contents.join("lib").join(library.abi.android_name());
			fs::create_dir_all(&folder).map_err(PackageError::io(&folder))?;
			let target = folder.join(crate::LIBRARY_FILE);
			fs::copy(library.path, &target).map_err(PackageError::io(library.path))?;
		}

		let unaligned = work.join("unaligned.apk");
		tool::run(
			"aapt2",
			Command::new(self.build_tool("aapt2"))
				.args(["link", "--manifest"])
				.arg(inputs.shell.join("AndroidManifest.xml"))
				.arg("-I")
				.arg(self.android_jar())
				.arg("-o")
				.arg(&unaligned),
		)?;
		// 共有ライブラリは展開せずに APK から直接読み込むので、圧縮しない（0）。
		tool::run(
			"jar",
			Command::new(self.java_tool("jar"))
				.arg("uf0M")
				.arg(&unaligned)
				.arg("-C")
				.arg(&contents)
				.arg("."),
		)?;

		let apk = work.join("aligned.apk");
		let zipalign = self.build_tool("zipalign");
		tool::run(
			"zipalign",
			Command::new(&zipalign)
				.args(["-f", "-P", "16", "4"])
				.args([&unaligned, &apk]),
		)?;
		self.sign(&apk)?;
		tool::run(
			"zipalign -c",
			Command::new(&zipalign)
				.args(["-c", "-P", "16", "4"])
				.arg(&apk),
		)?;
		Ok(apk)
	}

	/// Java のソースを `classes.dex` に変換し、`contents` に置く。
	fn compile_java(
		&self,
		sources: &Path,
		work: &Path,
		contents: &Path,
	) -> Result<(), PackageError> {
		let classes = work.join("classes.jar");
		let folder = work.join("classes");
		fs::create_dir_all(&folder).map_err(PackageError::io(&folder))?;
		tool::run(
			"javac",
			Command::new(self.java_tool("javac"))
				.args(["-encoding", "UTF-8", "--release", "11", "-Xlint:-options"])
				.arg("-classpath")
				.arg(self.android_jar())
				.arg("-d")
				.arg(&folder)
				.args(find_files(sources, "java")?),
		)?;
		tool::run(
			"jar",
			Command::new(self.java_tool("jar"))
				.arg("cf0M")
				.arg(&classes)
				.arg("-C")
				.arg(&folder)
				.arg("."),
		)?;
		tool::run(
			"d8",
			Command::new(self.java_tool("java"))
				.arg("-cp")
				.arg(self.build_jar("d8.jar"))
				.args(["com.android.tools.r8.D8", "--min-api"])
				.arg(MIN_SDK.to_string())
				.arg("--lib")
				.arg(self.android_jar())
				.arg("--output")
				.arg(contents)
				.arg(&classes),
		)
	}

	/// 開発用の鍵で署名する。整列は崩れない。
	fn sign(&self, apk: &Path) -> Result<(), PackageError> {
		let keystore = keystore::ensure(&self.java_tool("keytool"))?;
		let password = format!("pass:{}", keystore::PASSWORD);
		tool::run(
			"apksigner",
			Command::new(self.java_tool("java"))
				.arg("-jar")
				.arg(self.build_jar("apksigner.jar"))
				.arg("sign")
				.arg("--ks")
				.arg(&keystore)
				.args(["--ks-key-alias", keystore::ALIAS])
				.args(["--ks-pass", &password, "--key-pass", &password])
				// 整列を保つ。既定では 4 KB に詰め直すことがある。
				.args(["--alignment-preserved", "true"])
				.args(["--v4-signing-enabled", "false"])
				.arg(apk),
		)
	}
}

/// 拡張子が一致するファイルを、フォルダーの中から名前の順に集める。
fn find_files(folder: &Path, extension: &str) -> Result<Vec<PathBuf>, PackageError> {
	let mut found = Vec::new();
	let mut pending = vec![folder.to_owned()];
	while let Some(folder) = pending.pop() {
		for entry in fs::read_dir(&folder).map_err(PackageError::io(&folder))? {
			let path = entry.map_err(PackageError::io(&folder))?.path();
			if path.is_dir() {
				pending.push(path);
			} else if path.extension().is_some_and(|e| e == extension) {
				found.push(path);
			}
		}
	}
	found.sort();
	Ok(found)
}
