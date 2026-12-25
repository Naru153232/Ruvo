//! モジュールの式を検査し、文字列で指定した import() を同梱関数の呼び出しに置き換える。

use oxc::allocator::{Allocator, TakeIn, Vec as ArenaVec};
use oxc::ast::ast::{
	AccessorProperty, AccessorPropertyType, Argument, ArrowFunctionExpression, AwaitExpression,
	BindingIdentifier, Decorator, Expression, ForOfStatement, Function, ImportMeta, Program,
	StringLiteral, VariableDeclaration, VariableDeclarationKind,
};
use oxc::ast::builder::AstBuilder;
use oxc::ast_visit::{VisitMut, walk_mut};
use oxc::span::Span;
use oxc::syntax::scope::ScopeFlags;

use crate::{css_modules::is_css_module, resolve::is_css};

const LOADER: &str = "__importAsync";

/// 静的な import と同じ解決処理を使い、変換後のソースマップに元の範囲を残す。
pub(crate) fn rewrite<'a>(
	allocator: &'a Allocator,
	program: &mut Program<'a>,
	mut resolve: impl FnMut(&mut StringLiteral<'a>) -> Option<String>,
) -> Vec<(usize, &'static str)> {
	let mut visitor = Expressions {
		builder: AstBuilder::new(allocator),
		resolve: &mut resolve,
		found: Vec::new(),
		depth: 0,
		lazy: false,
		shadow: None,
	};

	// 先頭の `#!` は関数の本体に入れると構文エラーになる。
	if let Some(hashbang) = &program.hashbang {
		visitor.found.push((
			hashbang.span.start as usize,
			"A leading #! line is not supported. Remove it",
		));
	}

	visitor.visit_program(program);

	if visitor.lazy
		&& let Some(offset) = visitor.shadow
	{
		visitor.found.push((
			offset,
			"rename __importAsync; it is reserved for dynamic import()",
		));
	}

	visitor.found
}

struct Expressions<'a, 'b> {
	builder: AstBuilder<'a>,
	resolve: &'b mut dyn FnMut(&mut StringLiteral<'a>) -> Option<String>,
	found: Vec<(usize, &'static str)>,
	depth: usize,
	lazy: bool,
	shadow: Option<usize>,
}

impl<'a> VisitMut<'a> for Expressions<'a, '_> {
	/// 計算式や属性をホストへ渡さず、ビルド時に解決できた ID だけを引数にする。
	fn visit_expression(&mut self, expression: &mut Expression<'a>) {
		let Expression::ImportExpression(import) = expression else {
			return walk_mut::walk_expression(self, expression);
		};
		let span = import.span;
		let offset = span.start as usize;

		if import.options.is_some() || import.phase.is_some() {
			self.found.push((
				offset,
				"dynamic import() does not support options or phases",
			));
			return;
		}

		let Expression::StringLiteral(literal) = &mut import.source else {
			self.found
				.push((offset, "dynamic import() requires a string literal"));
			return;
		};
		let Some(target) = (self.resolve)(literal) else {
			return;
		};

		if is_css(&target) && !is_css_module(&target) {
			self.found
				.push((offset, "use a static import for global CSS"));
			return;
		}

		self.lazy = true;
		let builder = &self.builder;
		let callee =
			Expression::new_identifier(Span::new(span.start, span.start + 6), LOADER, builder);
		let argument = Argument::from(import.source.take_in(builder));
		let args = ArenaVec::from_array_in([argument], builder);

		*expression = Expression::new_call_expression(span, callee, None, args, false, builder);
	}

	/// 関数の引数などがローダーを隠す場合は、意図しない関数を呼ぶ前に診断する。
	fn visit_binding_identifier(&mut self, binding: &mut BindingIdentifier<'a>) {
		if binding.name == LOADER {
			self.shadow = Some(binding.span.start as usize);
		}
	}

	/// `import.meta` は未対応。
	fn visit_import_meta(&mut self, meta: &mut ImportMeta) {
		self.found
			.push((meta.span.start as usize, "import.meta is not supported"));
	}

	/// モジュール直下の `await` は使えない。
	fn visit_await_expression(&mut self, expression: &mut AwaitExpression<'a>) {
		if self.depth == 0 {
			self.found.push((
				expression.span.start as usize,
				"top-level await is not supported",
			));
		}

		walk_mut::walk_await_expression(self, expression);
	}

	/// モジュール直下の `for await` も、直下の `await` と同じく使えない。
	fn visit_for_of_statement(&mut self, statement: &mut ForOfStatement<'a>) {
		if statement.r#await && self.depth == 0 {
			self.found.push((
				statement.span.start as usize,
				"for await at the module top level is not supported. Put it inside an async function",
			));
		}

		walk_mut::walk_for_of_statement(self, statement);
	}

	/// デコレーターは変換せずに残り、実行時に構文エラーになるため、ここで知らせる。
	fn visit_decorator(&mut self, decorator: &mut Decorator<'a>) {
		self.found.push((
			decorator.span.start as usize,
			"Decorators are not supported",
		));
		walk_mut::walk_decorator(self, decorator);
	}

	/// `accessor` は変換されずに残り、実行時に構文エラーになる。
	fn visit_accessor_property(&mut self, property: &mut AccessorProperty<'a>) {
		if property.r#type == AccessorPropertyType::AccessorProperty {
			self.found.push((
				property.span.start as usize,
				"accessor fields are not supported. Write get and set",
			));
		}

		walk_mut::walk_accessor_property(self, property);
	}

	/// `using` を読めない JavaScript エンジンがあるため、どのホスト向けでも知らせる。
	fn visit_variable_declaration(&mut self, declaration: &mut VariableDeclaration<'a>) {
		if matches!(
			declaration.kind,
			VariableDeclarationKind::Using | VariableDeclarationKind::AwaitUsing
		) {
			self.found.push((
				declaration.span.start as usize,
				"using declarations are not supported. Clean up with try and finally",
			));
		}

		walk_mut::walk_variable_declaration(self, declaration);
	}

	/// 関数の中かどうかを数える。
	fn visit_function(&mut self, function: &mut Function<'a>, flags: ScopeFlags) {
		self.depth += 1;
		walk_mut::walk_function(self, function, flags);
		self.depth -= 1;
	}

	/// アロー関数も同じ。
	fn visit_arrow_function_expression(&mut self, arrow: &mut ArrowFunctionExpression<'a>) {
		self.depth += 1;
		walk_mut::walk_arrow_function_expression(self, arrow);
		self.depth -= 1;
	}
}
