//! 配布用 JS の位置から、アプリの元の行を引けることと、対応表に不要な内容がないことを確かめる。

use std::fs;

use oxc_sourcemap::SourceMap;
use ruvo_compiler::Compiler;

/// 元のソースでの行 (1 から) を、目印の文字で探せるようにしたアプリ。
const APP: &str = r#"import { Text, View, state } from "ruvo";
import { label } from "./label.ts";

type Unused = { removed: string };

export default function App() {
	const tally = state(
		0,
	);

	if (tally.value > 9) {
		throw new Error("app-marker");
	}

	return <View><Text>{label(tally.value)}</Text></View>;
}
"#;
const LABEL: &str = r#"interface Options {
	unused: number;
}

/** 数を見出しにする。 */
export function label(value: number): string {
	if (value < 0) {
		throw new Error("label-marker");
	}

	return `${value}`;
}
"#;

/// `text` の中で `needle` がある行と列を 0 から数える。列は UTF-16 の単位。
fn position(text: &str, needle: &str) -> (u32, u32) {
	let before = &text[..text.find(needle).unwrap()];
	let line = before.rsplit('\n').next().unwrap();

	(
		before.matches('\n').count() as u32,
		line.encode_utf16().count() as u32,
	)
}

/// 圧縮の有無にかかわらず、throw の位置が元のファイルの同じ行に戻る。
#[test]
fn positions_return_to_the_source_lines() {
	let root = tempfile::tempdir().unwrap();

	fs::create_dir(root.path().join("src")).unwrap();
	fs::write(root.path().join("src/App.tsx"), APP).unwrap();
	fs::write(root.path().join("src/label.ts"), LABEL).unwrap();
	let files = Compiler::new(root.path(), "src/App.tsx")
		.build_all()
		.unwrap();

	for minify in [true, false] {
		let plain = files.package(true, minify).unwrap();
		let bundle = files.package_with_map(true, minify).unwrap();
		let text = bundle.map.unwrap();
		let map = SourceMap::from_json_string(&text).unwrap();
		let table = map.generate_lookup_table();

		assert!(plain.map.is_none());
		assert_eq!(plain.code, bundle.code);
		assert!(!bundle.code.contains("sourceMappingURL"));

		for (marker, source, id) in [
			("app-marker", APP, "src/App.tsx"),
			("label-marker", LABEL, "src/label.ts"),
		] {
			let (line, column) = position(&bundle.code, marker);
			let token = map.lookup_token(&table, line, column).unwrap();

			assert_eq!(map.get_source(token.get_source_id().unwrap()), Some(id));
			assert_eq!(token.get_src_line(), position(source, marker).0, "{minify}");
		}

		// 元のソースの中身と、ビルドした場所は入れない。
		assert!(!text.contains("marker"));
		assert!(!text.contains(root.path().to_str().unwrap()));
	}
}

/// 再配布の条件になる表記だけを残し、ほかのコメントは除く。
#[test]
fn license_comments_survive_compression() {
	let source = "/*! Example License */\nexport const a = 1; // メモ\n/** 説明 */\n\
		/** @license Other */\nexport function b() { return a; }\n";
	let root = tempfile::tempdir().unwrap();

	fs::write(root.path().join("a.js"), source).unwrap();
	fs::write(
		root.path().join("App.tsx"),
		"import { b } from './a.js';\nexport default function App() { return b(); }\n",
	)
	.unwrap();
	let bundled = Compiler::new(root.path(), "App.tsx")
		.build_all()
		.unwrap()
		.bundle()
		.unwrap();

	for code in [bundled, ruvo_compiler::compact("a.js", source).unwrap()] {
		assert!(code.contains("/*! Example License */"), "{code}");
		assert!(code.contains("@license Other"), "{code}");
		assert!(!code.contains("メモ") && !code.contains("説明"), "{code}");
	}

	assert!(ruvo_compiler::compact("a.js", "const = 1").is_err());
}
