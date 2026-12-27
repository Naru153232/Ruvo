//! `registerWidget()` の読み取りと、読み取れない書き方の診断を検査する。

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
		title: title.into(),
		size: size.map(str::to_string),
	}
}

/// 別名の呼び出しも、書いた順に集める。個数は限らない。
#[test]
fn collects_definitions_in_source_order() {
	let many: String = (0..30)
		.map(|index| {
			format!("add({{ name: \"w-{index}\", title: \"{index} 番\", content: Today }});\n")
		})
		.collect();
	let update = compile(&format!(
		r#"
		import {{ Text }} from "ruvo";
		import {{ registerWidget as add, type WidgetOptions }} from "ruvo/widgets";
		const Today = () => <Text>海</Text>;
		add({{ name: "today", "title": "今日 & 明日", size: "medium", content: Today }});
		add({{ title: `今週`, content: () => <Text>山</Text>, name: "week" }} satisfies WidgetOptions);
		{many}
		export default Today;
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

/// 同じ名前の自作の関数と、内側の同名の引数は対象にしない。
#[test]
fn ignores_other_functions() {
	let own =
		compile("function registerWidget(a) {} registerWidget(1);\nexport default () => null;");
	let shadowed = compile(
		"import { registerWidget } from 'ruvo/widgets';
		export default ({ registerWidget }) => registerWidget(1);",
	);

	assert!(own.unwrap().widgets.is_empty());
	assert!(shadowed.unwrap().widgets.is_empty());
}

/// ビルドのときに決まらない値と、ファイル直下でない呼び出しは、行を示して断る。
#[test]
fn rejects_definitions_unknown_at_build_time() {
	for (statement, message) in [
		("registerWidget({ name: id, title: 'a' });", "plain strings"),
		("registerWidget({ ...rest });", "plain strings"),
		("registerWidget({ [id]: 'a' });", "plain strings"),
		("registerWidget(rest);", "plain strings"),
		(
			"registerWidget({ name: 'a', title: `${id}` });",
			"plain strings",
		),
		("registerWidget({ name: 'a' });", "both name and title"),
		(
			"registerWidget({ name: 'a', title: 'a', size: 'huge' });",
			"small",
		),
		(
			"function add() { registerWidget({ name: 'a', title: 'a' }); }",
			"top level",
		),
		(
			"if (id) registerWidget({ name: 'a', title: 'a' });",
			"top level",
		),
		("const add = registerWidget;", "top level"),
	] {
		let error = compile(&format!(
			"import {{ registerWidget }} from \"ruvo/widgets\";\n\
			 const id = String(1), rest = {{}};\nexport default () => null;\n{statement}\n"
		))
		.unwrap_err();

		assert_eq!(error.0.len(), 1, "{statement}");
		assert_eq!(error.0[0].line, Some(4), "{statement}");
		assert!(error.0[0].message.contains(message), "{statement}: {error}");
	}
}
