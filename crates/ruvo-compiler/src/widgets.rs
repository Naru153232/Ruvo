//! ソースに書かれた `registerWidget()` から、ビルドのときに OS へ登録するウィジェットの一覧を作る。
//!
//! 種類の一覧は、アプリを動かす前に OS へ渡す必要がある。そのため名前などは固定の文字列に限り、
//! 読み取れない書き方は、実行時に気付くのではなく変換のときに知らせる。

use std::collections::HashSet;

use oxc::ast::ast::{
	CallExpression, Expression, IdentifierReference, ImportDeclarationSpecifier,
	ObjectPropertyKind, Program, Statement,
};
use oxc::ast_visit::Visit;
use oxc::semantic::{Scoping, SymbolId};
use oxc::span::GetSpan;
use serde::{Deserialize, Serialize};

use crate::module::name_of;

/// `registerWidget` を公開する SDK のモジュール。
const MODULE: &str = "ruvo/widgets";
const FIXED: &str = "Write name, title and size of registerWidget() as plain strings. They are registered with the OS at build time";
const REQUIRED: &str = "registerWidget() needs both name and title";
const SIZE: &str = "size of registerWidget() must be small, medium or large";
const NESTED: &str = "Call registerWidget() at the top level of a file, outside components and functions. Write it next to render() in src/index.ts";

/// `registerWidget()` 1つ分。名前と題名の文字の検査は、設定ファイルのものと合わせて CLI が行う。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetDefinition {
	pub name: String,
	pub title: String,
	/// `small`、`medium`、`large` のどれか。省略時は None。
	pub size: Option<String>,
}

/// 集めた定義と、誤りの位置と説明。
#[derive(Default)]
pub(crate) struct Found {
	pub widgets: Vec<WidgetDefinition>,
	pub errors: Vec<(usize, &'static str)>,
}

/// ファイル直下の呼び出しを集める。`registerWidget` の import がなければ何も調べない。
pub(crate) fn find(program: &Program<'_>, scoping: &Scoping) -> Found {
	let mut calls = Calls {
		functions: functions(program),
		scoping,
		accepted: HashSet::new(),
		found: Found::default(),
	};

	if calls.functions.is_empty() {
		return calls.found;
	}

	for statement in &program.body {
		if let Statement::ExpressionStatement(statement) = statement
			&& let Expression::CallExpression(call) = &statement.expression
			&& let Expression::Identifier(callee) = &call.callee
			&& calls.registers(callee)
		{
			calls.accepted.insert(callee.span.start);

			match define(call) {
				Ok(widget) => calls.found.widgets.push(widget),
				Err((offset, message)) => calls.found.errors.push((offset as usize, message)),
			}
		}
	}

	// 部品の中や条件の中の呼び出しと、別の変数への代入は、登録の有無が決まらない。
	calls.visit_program(program);
	calls.found
}

/// `registerWidget` を取り込んだ束縛。別名も含める。
fn functions(program: &Program<'_>) -> HashSet<SymbolId> {
	let mut found = HashSet::new();

	for statement in &program.body {
		let Statement::ImportDeclaration(import) = statement else {
			continue;
		};

		if import.source.value.as_str() != Some(MODULE) {
			continue;
		}

		for specifier in import.specifiers.iter().flatten() {
			if let ImportDeclarationSpecifier::ImportSpecifier(named) = specifier
				&& name_of(&named.imported) == "registerWidget"
				&& let Some(id) = named.local.symbol_id.get()
			{
				found.insert(id);
			}
		}
	}

	found
}

struct Calls<'s> {
	functions: HashSet<SymbolId>,
	scoping: &'s Scoping,
	/// ファイル直下の呼び出しに書かれた名前の位置。
	accepted: HashSet<u32>,
	found: Found,
}

impl Calls<'_> {
	/// 名前が、取り込んだ `registerWidget` を指すか。
	fn registers(&self, name: &IdentifierReference<'_>) -> bool {
		name.reference_id
			.get()
			.and_then(|id| self.scoping.get_reference(id).symbol_id())
			.is_some_and(|id| self.functions.contains(&id))
	}
}

impl<'a> Visit<'a> for Calls<'_> {
	/// ファイル直下の呼び出し以外で使っていれば、誤りを残す。
	fn visit_identifier_reference(&mut self, name: &IdentifierReference<'a>) {
		if self.registers(name) && !self.accepted.contains(&name.span.start) {
			self.found.errors.push((name.span.start as usize, NESTED));
		}
	}
}

/// 引数のオブジェクトを読む。固定の文字列でなければ、その位置と説明を返す。
fn define(call: &CallExpression<'_>) -> Result<WidgetDefinition, (u32, &'static str)> {
	let argument = (call.arguments.first())
		.and_then(|argument| argument.as_expression())
		.map(Expression::get_inner_expression);
	let Some(Expression::ObjectExpression(options)) = argument else {
		return Err((call.span.start, FIXED));
	};
	let mut values = [None, None, None];

	for item in &options.properties {
		let ObjectPropertyKind::ObjectProperty(property) = item else {
			// `...options` の中身は、実行するまで分からない。
			return Err((item.span().start, FIXED));
		};
		let Some(key) = property.key.static_name() else {
			return Err((property.span.start, FIXED));
		};
		let index = match key.as_str() {
			Some("name") => 0,
			Some("title") => 1,
			Some("size") => 2,
			_ => continue,
		};
		let Some(text) = fixed(&property.value) else {
			return Err((property.span.start, FIXED));
		};

		if index == 2 && !matches!(text.as_str(), "small" | "medium" | "large") {
			return Err((property.span.start, SIZE));
		}

		values[index] = Some(text);
	}

	let [Some(name), Some(title), size] = values else {
		return Err((call.span.start, REQUIRED));
	};

	Ok(WidgetDefinition { name, title, size })
}

/// 固定の文字列を取り出す。
fn fixed(value: &Expression<'_>) -> Option<String> {
	match value.get_inner_expression() {
		Expression::StringLiteral(text) => text.value.as_str().map(str::to_string),
		Expression::TemplateLiteral(text) => text.single_quasi()?.as_str().map(str::to_string),
		_ => None,
	}
}
