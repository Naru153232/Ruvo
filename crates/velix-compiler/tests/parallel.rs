//! 複数のスレッドで先に変換しても、評価順、差分、診断が逐次の場合と変わらないことを確かめる。

use std::fs;
use std::path::Path;

use velix_compiler::Compiler;

const SCREENS: usize = 48;

/// ルートからの相対パスに書く。
fn write(root: &Path, file: &str, text: &str) {
	let path = root.join(file);

	fs::create_dir_all(path.parent().unwrap()).unwrap();
	fs::write(path, text).unwrap();
}

/// 画面ごとに部品、共有の関数、CSS、CSS Modules を持つ 3 段のプロジェクトを作る。
fn project() -> tempfile::TempDir {
	let folder = tempfile::tempdir().unwrap();
	let root = folder.path();
	let mut app = String::from("import { View } from \"velix\";\nimport \"./base.css\";\n");

	for index in 0..SCREENS {
		app.push_str(&format!(
			"import {{ Screen{index} }} from \"./screens/s{index}\";\n"
		));
		write(
			root,
			&format!("src/screens/s{index}.tsx"),
			&format!(
				"import {{ state, Text }} from \"velix\";\n\
				 import {{ label }} from \"../shared\";\n\
				 import {{ part{index} }} from \"./part{index}\";\n\
				 import \"./s{index}.css\";\n\
				 import styles from \"./s{index}.module.css\";\n\
				 export function Screen{index}() {{\n\
				 \tconst count = state({index});\n\
				 \treturn <Text className={{styles.title}}>{{label(count.value)}}{{part{index}}}</Text>;\n\
				 }}\n"
			),
		);
		write(
			root,
			&format!("src/screens/part{index}.ts"),
			&format!(
				"import {{ label }} from \"../shared\";\nexport const part{index} = label({index});\n"
			),
		);
		write(
			root,
			&format!("src/screens/s{index}.css"),
			&format!(".s{index} {{ gap: {index}px; }}\n"),
		);
		write(
			root,
			&format!("src/screens/s{index}.module.css"),
			&format!("@import \"../base.css\";\n.title {{ width: {index}px; }}\n"),
		);
	}

	app.push_str("export default function App() {\n\treturn (\n\t\t<View>\n");

	for index in 0..SCREENS {
		app.push_str(&format!("\t\t\t<Screen{index} />\n"));
	}

	app.push_str("\t\t</View>\n\t);\n}\n");
	write(root, "src/App.tsx", &app);
	write(
		root,
		"src/shared.ts",
		"export const label = (n: number): string => `画面 ${n}`;\n",
	);
	write(root, "src/base.css", ".base { color: black; }\n");
	folder
}

/// 依存先を先に、import を書いた順に並べる。スタイルも同じ順になる。
#[test]
fn evaluation_order_follows_the_imports() {
	let folder = project();
	let update = Compiler::new(folder.path(), "src/App.tsx")
		.build_all()
		.unwrap();
	let ids: Vec<&str> = update.modules.iter().map(|m| m.id.as_str()).collect();
	let at = |id: &str| ids.iter().position(|found| *found == id).unwrap();

	assert_eq!(*ids.last().unwrap(), "src/App.tsx");

	for index in 0..SCREENS {
		let screen = at(&format!("src/screens/s{index}.tsx"));

		assert!(at("src/shared.ts") < at(&format!("src/screens/part{index}.ts")));
		assert!(at(&format!("src/screens/part{index}.ts")) < screen);
		assert!(at(&format!("src/screens/s{index}.module.css")) < screen);

		if index > 0 {
			assert!(at(&format!("src/screens/s{}.tsx", index - 1)) < screen);
		}
	}

	let styles: Vec<&str> = update.styles.iter().map(|s| s.id.as_str()).collect();

	assert_eq!(styles[0], "src/base.css");
	assert_eq!(styles[1], "src/screens/s0.css");
	assert_eq!(styles[2], "src/screens/s0.module.css");
	assert_eq!(styles.len(), 1 + SCREENS * 2);
}

/// 何度変換しても同じ結果になり、1 件ずつ変換し直した結果とも一致する。
#[test]
fn repeated_builds_match_incremental_rebuilds() {
	let folder = project();
	let root = folder.path();
	let first = Compiler::new(root, "src/App.tsx").build_all().unwrap();

	// 1 スレッドの逐次の結果を基準に、スレッド数を変えても全件が一致する。
	for threads in [1, 2, 3, 8, 1, 8] {
		let update = Compiler::new(root, "src/App.tsx")
			.with_max_threads(threads)
			.build_all()
			.unwrap();

		assert_eq!(update, first, "threads {threads}");
	}

	// 全ファイルを変更として渡すと、逐次の経路で 1 件ずつ変換し直す。
	let mut compiler = Compiler::new(root, "src/App.tsx");

	compiler.build_all().unwrap();

	let every: Vec<_> = first.modules.iter().map(|m| m.id.clone().into()).collect();
	let changes = compiler.apply_changes(&every).unwrap();

	assert!(changes.is_empty());
	assert_eq!(compiler.snapshot().unwrap(), first);
}

/// 複数のファイルが壊れていても、診断は import の順に 1 件ずつ出る。直せば全件を返す。
#[test]
fn diagnostics_keep_their_order_and_recover() {
	let folder = project();
	let root = folder.path();
	let expected = Compiler::new(root, "src/App.tsx").build_all().unwrap();
	let broken = [40, 3, 17];
	let sources: Vec<String> = (broken.iter())
		.map(|index| fs::read_to_string(root.join(format!("src/screens/part{index}.ts"))).unwrap())
		.collect();

	for index in broken {
		write(
			root,
			&format!("src/screens/part{index}.ts"),
			"export const = ;\n",
		);
	}

	write(root, "src/screens/s9.css", ".s9 { gap: 9px; }\n}}}{ ;");

	let sequential = Compiler::new(root, "src/App.tsx")
		.with_max_threads(1)
		.build_all()
		.unwrap_err();
	let mut compiler = Compiler::new(root, "src/App.tsx").with_max_threads(8);
	let errors = compiler.build_all().unwrap_err();

	assert_eq!(errors, sequential);

	let files: Vec<&str> = errors.0.iter().map(|d| d.file.as_str()).collect();

	assert_eq!(
		files,
		[
			"src/screens/part3.ts",
			"src/screens/s9.css",
			"src/screens/part17.ts",
			"src/screens/part40.ts",
		]
	);
	assert!(errors.0.iter().all(|d| d.line.is_some()));
	assert!(compiler.snapshot().is_none());

	for (index, source) in broken.iter().zip(&sources) {
		write(root, &format!("src/screens/part{index}.ts"), source);
	}

	write(root, "src/screens/s9.css", ".s9 { gap: 9px; }\n");

	let fixed = compiler.apply_changes(&["src/screens".into()]).unwrap();

	assert_eq!(fixed, expected);
}
