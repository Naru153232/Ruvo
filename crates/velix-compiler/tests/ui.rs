//! JSX の固定・動的な記述の集計を、名前解決と増分変換を含めて検証する。

use std::fs;
use velix_compiler::{Compiler, UiCounts};

/// フラグメントは集計せず、組み込み要素を別名と局所的な同名の束縛から区別する。
#[test]
fn distinguishes_nested_hosts_from_shadowed_components() {
	let root = tempfile::tempdir().unwrap();

	fs::write(
		root.path().join("App.tsx"),
		r#"
		import { View as Row, Text, Input } from "velix";
		function pair() {
			return <Row className="pair"><Text>海</Text><text aria-hidden={true}>{42}</text></Row>;
		}
		function render(Text) { return <Text>同名の引数</Text>; }
		export default function App() {
			return <><Input /><Row>{pair()}</Row><view /><Custom /></>;
		}
	"#,
	)
	.unwrap();
	let mut compiler = Compiler::new(root.path(), "App.tsx");

	assert!(compiler.ui_summary().is_none());
	let update = compiler.build_all().unwrap();

	assert_eq!(
		compiler.ui_summary().unwrap()["App.tsx"],
		UiCounts {
			static_elements: 4,
			static_leaves: 3,
			dynamic_elements: 4,
		}
	);
	assert!(
		!serde_json::to_string(&update)
			.unwrap()
			.contains("staticElements")
	);
	assert!(!update.bundle().unwrap().contains("staticElements"));
}

/// 親は動的な子の影響を受けるが、隣の固定ラベルは独立している。
#[test]
fn rejects_nonliteral_attributes_and_expressions() {
	let root = tempfile::tempdir().unwrap();

	fs::write(
		root.path().join("tree.jsx"),
		r#"
		export const tree = <view>
			<text class="label">時刻</text>
			<text>{clock.value}</text>
			<view><button onPress={start}>開始</button></view>
			<text {...style}>展開</text>
			<text style={{ color: "blue" }} />
			<text key={value}>位置</text>
			<view>{...items}</view>
		</view>;
	"#,
	)
	.unwrap();
	let mut compiler = Compiler::new(root.path(), "tree.jsx");

	compiler.build_all().unwrap();
	let counts = &compiler.ui_summary().unwrap()["tree.jsx"];

	assert_eq!(counts.static_elements, 1);
	assert_eq!(counts.static_leaves, 1);
	assert_eq!(counts.dynamic_elements, 8);
}

/// 遅延先を含めて集計し、失敗した変更を除外し、復旧と削除に追従する。
#[test]
fn reports_only_last_valid_graph() {
	let root = tempfile::tempdir().unwrap();
	let entry = root.path().join("app.ts");
	let page = root.path().join("page.tsx");

	fs::write(&entry, "export const open = () => import('./page');").unwrap();
	fs::write(&page, "export const node = <text>固定</text>;").unwrap();
	fs::write(root.path().join("unused.tsx"), "const x = <view />;").unwrap();
	let mut compiler = Compiler::new(root.path(), "app.ts");

	compiler.build_all().unwrap();
	let first = compiler.ui_summary().unwrap().clone();

	assert_eq!(first.len(), 1);
	assert_eq!(first["page.tsx"].static_elements, 1);
	fs::write(&page, "export const node = <text>").unwrap();
	assert!(compiler.apply_changes(std::slice::from_ref(&page)).is_err());
	assert_eq!(compiler.ui_summary(), Some(&first));
	fs::write(&page, "export const node = <text>{value}</text>;").unwrap();
	compiler.apply_changes(&[page]).unwrap();
	let counts = &compiler.ui_summary().unwrap()["page.tsx"];

	assert_eq!((counts.static_elements, counts.dynamic_elements), (0, 1));
	fs::write(&entry, "export const id = 0;").unwrap();
	compiler.apply_changes(&[entry]).unwrap();
	assert!(compiler.ui_summary().unwrap().is_empty());
}
