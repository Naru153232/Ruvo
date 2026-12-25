//! 変換したモジュールを開発中と同梱版の両方で実行し、評価の順、名前の衝突、
//! カスタムフックの状態が標準の TypeScript と同じ結果になるかを検査する。

mod common;

use common::App;
use std::fs;
use velix_compiler::{Compiler, UpdateSet};
use velix_js_quickjs::QuickJsEngine;
use velix_platform::JsEngine;

/// `src/` の下に置いたファイルを、entry から全変換する。
fn compile(entry: &str, files: &[(&str, &str)]) -> UpdateSet {
	let root = tempfile::tempdir().unwrap();

	fs::create_dir(root.path().join("src")).unwrap();

	for (name, body) in files {
		fs::write(root.path().join("src").join(name), body).unwrap();
	}

	Compiler::new(root.path(), &format!("src/{entry}"))
		.build_all()
		.unwrap_or_else(|error| panic!("{error}"))
}

/// 開発中と同じ読み込み方で実行し、時刻を 10 秒進めるまでの記録を返す。
/// タイマーの時刻には変換や評価の実時間も入るので、遅い環境でも届くよう大きく進める。
fn development(entry: &str, files: &[(&str, &str)]) -> Vec<String> {
	let mut app = App::from_js(QuickJsEngine::new().unwrap());

	app.engine
		.apply_update(compile(entry, files).into_update(1));

	for _ in 0..10 {
		app.advance(1000.0);
	}

	assert!(app.errors().is_empty(), "{:?}", app.errors());

	app.record.borrow().logs.clone()
}

/// 同梱版を実行し、時刻を 10 秒進めるまでの記録を返す。
fn packaged(entry: &str, files: &[(&str, &str)]) -> Vec<String> {
	let mut js = QuickJsEngine::new().unwrap();
	let mut logs = Vec::new();

	js.eval("application.js", &compile(entry, files).bundle().unwrap())
		.unwrap();
	assert_eq!(js.call("start", "").unwrap(), "true");

	for step in 0..=10 {
		if step > 0 {
			js.call("tick", &(step * 1000).to_string()).unwrap();
		}

		let text = js.call("drain", "").unwrap();

		if text.is_empty() {
			continue;
		}

		let output: serde_json::Value = serde_json::from_str(&text).unwrap();

		assert_eq!(output["errors"], serde_json::json!([]));

		for pair in output["logs"].as_array().unwrap() {
			logs.push(pair[1].as_str().unwrap().to_string());
		}
	}

	logs
}

/// 開発中と同梱版の記録が、どちらも `expected` と同じかを調べる。
fn check(entry: &str, files: &[(&str, &str)], expected: &[&str]) {
	assert_eq!(development(entry, files), expected, "開発中");
	assert_eq!(packaged(entry, files), expected, "同梱版");
}

/// 循環する barrel でも、先に書いた `export *` の名前は次の依存の評価中に読める。
#[test]
fn a_circular_barrel_exposes_earlier_stars_to_later_modules() {
	check(
		"main.ts",
		&[
			("main.ts", "import { B } from \"./i\";\nconsole.log(B);\n"),
			(
				"i.ts",
				"export * from \"./a\";\nexport * from \"./b\";\nexport const local = 1;\n",
			),
			("a.ts", "export const A = 1;\n"),
			(
				"b.ts",
				"import { A } from \"./i\";\nexport const B = A + 1;\n",
			),
		],
		&["2"],
	);
}

/// 依存は、import と export from のどちらで書いても書いた順に評価する。
#[test]
fn imports_and_reexports_run_in_source_order() {
	check(
		"main.ts",
		&[
			(
				"main.ts",
				"export * from \"./a\";\nexport { b } from \"./b\";\nimport \"./c\";\nexport * as d from \"./d\";\nimport { e } from \"./e\";\nconsole.log(e);\n",
			),
			("a.ts", "console.log(\"a\");\nexport const a = 1;\n"),
			("b.ts", "console.log(\"b\");\nexport const b = 1;\n"),
			("c.ts", "console.log(\"c\");\n"),
			("d.ts", "console.log(\"d\");\nexport const d = 1;\n"),
			("e.ts", "export const e = \"e\";\n"),
		],
		&["a", "b", "c", "d", "e"],
	);
}

/// default export したカスタムフックを 2 回使い、呼び出し側に同じ名前があっても混ざらない。
#[test]
fn a_default_exported_hook_keeps_its_own_state_for_each_call() {
	check(
		"App.tsx",
		&[
			(
				"useCount.ts",
				"import { computed, state } from \"velix\";\nexport default function useCount(initial: number) {\n\tconst n = state(initial);\n\tconst twice = computed(() => n.value * 2);\n\treturn { n, twice };\n}\n",
			),
			(
				"App.tsx",
				r#"import { computed, state, useEffect, View } from "velix";
import useCount from "./useCount";
export default function App() {
	const n = state(100);
	const own = computed(() => n.value + 1);
	const a = useCount(1);
	const b = useCount(10);
	console.log([n.value, own.value, a.n.value, a.twice.value, b.n.value, b.twice.value].join(" "));
	useEffect(() => {
		const timer = setTimeout(() => { b.n.value = 11; }, 20);
		return () => clearTimeout(timer);
	}, []);
	return <View />;
}
"#,
			),
		],
		&["100 101 1 2 10 20", "100 101 1 2 11 22"],
	);
}

/// 大文字の関数を普通の関数として呼んでも、呼び出しごとに state を分ける。
#[test]
fn a_component_called_as_a_function_does_not_share_state() {
	check(
		"App.tsx",
		&[(
			"App.tsx",
			r#"import { state, useEffect, useState, View } from "velix";
function Row(initial: number) {
	const [n, setN] = useState(initial);
	return { n, setN };
}
export default function App() {
	const n = state(0);
	const a = Row(1);
	const b = Row(2);
	console.log([n.value, a.n, b.n].join(" "));
	useEffect(() => {
		const timer = setTimeout(() => a.setN(5), 20);
		return () => clearTimeout(timer);
	}, []);
	return <View />;
}
"#,
		)],
		&["0 1 2", "0 5 2"],
	);
}

/// 変換が使う内部の名前を、利用者が宣言や仮引数に使える。
#[test]
fn user_names_do_not_collide_with_generated_names() {
	check(
		"main.ts",
		&[
			(
				"main.ts",
				r#"import value, { one, __export as renamed, change } from "./names";
import { one as again } from "./names";
const __m0 = 10;
function add(__m1: number) { return __m1 + one + again; }
change();
console.log([value, one, renamed, __m0, add(5)].join(" "));
"#,
			),
			(
				"names.ts",
				r#"const __default = 3;
const { __import, other: __exportStar = 7 } = { __import: 4 } as { __import: number; other?: number };
export let __export = 1;
class __importAsync { static kind = "class"; }
export const one = 1;
export function change() {
	({ __export } = { __export: __export + 1 });
	__export += 1;
	const shorthand = { __import, __exportStar };
	console.log(JSON.stringify(shorthand), __importAsync.kind, __default);
}
export default (__default + __import);
"#,
			),
		],
		&["{\"__import\":4,\"__exportStar\":7} class 3", "7 1 3 10 7"],
	);
}
