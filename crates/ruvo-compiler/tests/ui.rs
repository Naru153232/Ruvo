//! JSX の固定・動的な記述の集計を、名前解決と増分変換を含めて検証する。

use ruvo_compiler::{Compiler, UiCounts};
use std::fs;

/// フラグメントは集計せず、組み込み要素を別名と局所的な同名の束縛から区別する。
#[test]
fn distinguishes_nested_hosts_from_shadowed_components() {
	let root = tempfile::tempdir().unwrap();

	fs::write(
		root.path().join("App.tsx"),
		r#"
		import { View as Row, Text, Input } from "ruvo";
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

/// 宣言元に基づいて別名、名前空間、複合部品を判別し、変換前の位置とともに再利用する。
#[test]
fn component_uses_keep_original_locations_and_bindings() {
	use ruvo_compiler::Component::*;

	let tmp = tempfile::tempdir().unwrap();
	let source = r#"import { GlassPanel as Panel, SymbolView as Symbol, type Tabs as TypeOnly } from "ruvo";
import * as UI from "ruvo";
import { NativeBottomTab as Tab, NativeBottomTabs } from "ruvo/native-tabs";
import * as Native from "ruvo/native-tabs";
import { WebView } from "ruvo/web-view";
import { PdfView } from "ruvo/pdf-view";
import { AppleSignInButton } from "ruvo/apple-sign-in";
import { FlatList as Rows } from "ruvo";
import type { GlassPanel } from "ruvo";
import { Tabs } from "./own";
// <Symbol /><Tabs /><UI.GlassPanel />
function Local(Panel, UI, Tab) { return <><Panel/><UI.Tabs/><Tab.View/></>; }
export default () => <>日本語<Panel><UI.Tabs /></Panel>
<NativeBottomTabs /><Tab.View><Tab.Item /></Tab.View><Native.NativeBottomTab.View />
<Symbol fallback={null}/><Symbol {...props}/><UI.SymbolView/>
<WebView fallback={<Tabs/>}/><WebView/><PdfView/><AppleSignInButton/>
<Rows/><TypeOnly/><GlassPanel/><Tabs/><UI.View/>
{available() ? <Symbol/> : <text/>}{available() && <WebView/>}
{available() && <UI.GlassPanel/>}
</>;
function Guarded() {
	if (available()) {
		return <PdfView/>;
	}

	return <text/>;
}"#;
	let app = tmp.path().join("App.tsx");

	fs::write(&app, source).unwrap();
	fs::write(tmp.path().join("own.ts"), "export const Tabs = () => null;").unwrap();
	let compile = || {
		let mut compiler =
			Compiler::new(tmp.path(), "App.tsx").with_cache(tmp.path().join("cache"));

		compiler.build_all().unwrap();
		compiler
	};
	let expected = [
		GlassPanel,
		Tabs,
		NativeBottomTabs,
		NativeBottomTab,
		NativeBottomTab,
		SymbolView,
		WebView,
		PdfView,
		AppleSignInButton,
		Missing("FlatList".into()),
		GlassPanel,
	];

	for mut compiler in [compile(), compile()] {
		let uses: Vec<_> = compiler
			.component_uses()
			.map(|(file, usage)| {
				assert_eq!(file, "App.tsx");
				usage
			})
			.collect();

		assert_eq!(
			uses.iter()
				.map(|item| item.component.clone())
				.collect::<Vec<_>>(),
			expected
		);
		assert_eq!(uses[0].line, 13);
		assert_eq!(
			uses[0].column,
			"export default () => <>日本語<".chars().count() as u32 + 1
		);
		fs::write(&app, "export default () => <view/>;").unwrap();
		compiler.apply_changes(std::slice::from_ref(&app)).unwrap();
		assert!(compiler.component_uses().next().is_none());
	}
}
