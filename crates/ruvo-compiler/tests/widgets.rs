//! `<WidgetElement>` の定義の読み取りと、読み取れない書き方の診断を検査する。

use std::fs;

use ruvo_compiler::{Compiler, Diagnostics, UpdateSet, WidgetDefinition};

/// 1 ファイルのアプリを変換する。
fn compile(source: &str) -> Result<UpdateSet, Diagnostics> {
	let root = tempfile::tempdir().unwrap();

	fs::write(root.path().join("App.tsx"), source).unwrap();
	Compiler::new(root.path(), "App.tsx").build_all()
}

/// 比べるための定義を作る。
fn widget(name: &str, title: &str, size: Option<&str>) -> WidgetDefinition {
	WidgetDefinition {
		name: name.into(),
		kind: None,
		title: title.into(),
		size: size.map(str::to_string),
	}
}

/// 別名、フラグメント、自作の部品、条件の中の定義を書いた順に集める。個数は限らない。
#[test]
fn collects_definitions_in_source_order() {
	let many: String = (0..30)
		.map(|index| format!("<W name=\"w-{index}\" title=\"{index} 番\" />"))
		.collect();
	let update = compile(&format!(
		r#"
		import {{ Fragment, View, Text }} from "ruvo";
		import {{ WidgetElement as W }} from "ruvo/widgets";
		function Layout({{ children }}) {{ return children; }}
		export default function App() {{
			return <Layout>
				<View />
				<W name="today" title="今日 & 明日" size="medium"><View><Text>海</Text></View></W>
				<Fragment>{{true && <W title={{`今週`}} name="week"><Text>山</Text></W>}}</Fragment>
				{many}
			</Layout>;
		}}
	"#
	))
	.unwrap();

	assert_eq!(update.widgets.len(), 32);
	assert_eq!(
		update.widgets[0],
		widget("today", "今日 & 明日", Some("medium"))
	);
	assert_eq!(update.widgets[1], widget("week", "今週", None));
	assert_eq!(update.widgets[31], widget("w-29", "29 番", None));
	assert!(update.package(true, true).unwrap().features.widgets);
}

/// 同じ名前の自作の部品は対象にしない。
#[test]
fn ignores_other_components() {
	let update = compile(
		"function WidgetElement() { return null; }
		export default () => <view><WidgetElement name={1} /></view>;",
	)
	.unwrap();

	assert!(update.widgets.is_empty());
}

/// ビルドのときに決まらない値と、画面の要素の中の定義は、行を示して断る。
#[test]
fn rejects_definitions_unknown_at_build_time() {
	for (element, message) in [
		("<WidgetElement name={id} title=\"a\" />", "plain strings"),
		("<WidgetElement {...rest} />", "plain strings"),
		(
			"<WidgetElement name=\"a\" title=\"&amp;\" />",
			"plain strings",
		),
		(
			"<WidgetElement name=\"a\" title={`${id}`} />",
			"plain strings",
		),
		("<WidgetElement name=\"a\" />", "both name and title"),
		(
			"<WidgetElement name=\"a\" title=\"a\" size=\"huge\" />",
			"small",
		),
		(
			"<View><WidgetElement name=\"a\" title=\"a\" /></View>",
			"top level",
		),
		(
			"<view><WidgetElement name=\"a\" title=\"a\" /></view>",
			"top level",
		),
		(
			"<WidgetElement name=\"a\" title=\"a\"><WidgetElement name=\"b\" title=\"b\" /></WidgetElement>",
			"top level",
		),
	] {
		let error = compile(&format!(
			"import {{ View }} from \"ruvo\";\nimport {{ WidgetElement }} from \"ruvo/widgets\";\n\
			 export default ({{ id, ...rest }}) =>\n{element};\n"
		))
		.unwrap_err();

		assert_eq!(error.0.len(), 1, "{element}");
		assert_eq!(error.0[0].line, Some(4), "{element}");
		assert!(error.0[0].message.contains(message), "{element}: {error}");
	}
}
