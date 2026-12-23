//! 取り込んだ名前への参照を `__m0.a` の形に書き換える。

use std::collections::{HashMap, HashSet};

use oxc::ast::ast::{
	CallExpression, ExportFromDeclaration, ExportNamedDeclaration, Expression, IdentifierReference,
	ImportDeclaration, ObjectProperty, TaggedTemplateExpression,
};
use oxc::ast_visit::{Visit, walk};
use oxc::semantic::{Scoping, SymbolId};
use oxc::span::{GetSpan, Span};

/// 取り込んだ名前への参照を書き換える。
pub(crate) struct References<'s> {
	pub(crate) scoping: &'s Scoping,
	pub(crate) bindings: &'s HashMap<SymbolId, String>,
	/// 呼び出される側にある参照の開始位置。`this` を渡さないよう包む。
	pub(crate) callees: HashSet<u32>,
	pub(crate) edits: Vec<(Span, String)>,
}

impl References<'_> {
	/// 参照先が import の束縛なら書き換え後の式を返す。
	fn target(&self, identifier: &IdentifierReference) -> Option<&String> {
		let reference = identifier.reference_id.get()?;
		let symbol = self.scoping.get_reference(reference).symbol_id()?;

		self.bindings.get(&symbol)
	}
}

impl<'a> Visit<'a> for References<'_> {
	/// 通常の参照。
	fn visit_identifier_reference(&mut self, identifier: &IdentifierReference<'a>) {
		if let Some(target) = self.target(identifier) {
			let call = self.callees.contains(&identifier.span.start);
			let text = if call {
				format!("(0, {target})")
			} else {
				target.clone()
			};

			self.edits.push((identifier.span, text));
		}
	}

	/// 呼び出し先を記録する。
	fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
		if let Expression::Identifier(callee) = &call.callee {
			self.callees.insert(callee.span().start);
		}

		walk::walk_call_expression(self, call);
	}

	/// タグ付きテンプレートも呼び出しになる。
	fn visit_tagged_template_expression(&mut self, tagged: &TaggedTemplateExpression<'a>) {
		if let Expression::Identifier(tag) = &tagged.tag {
			self.callees.insert(tag.span.start);
		}

		walk::walk_tagged_template_expression(self, tagged);
	}

	/// `{ a }` は `{ a: __m0.a }` にする。
	fn visit_object_property(&mut self, property: &ObjectProperty<'a>) {
		if property.shorthand
			&& let Expression::Identifier(identifier) = &property.value
			&& let Some(target) = self.target(identifier)
		{
			self.edits
				.push((property.span, format!("{}: {target}", identifier.name)));
			return;
		}

		walk::walk_object_property(self, property);
	}

	/// 文ごと消すので中は書き換えない。
	fn visit_import_declaration(&mut self, _: &ImportDeclaration<'a>) {}
	/// 文ごと消すので中は書き換えない。
	fn visit_export_named_declaration(&mut self, _: &ExportNamedDeclaration<'a>) {}
	/// 文ごと消すので中は書き換えない。
	fn visit_export_from_declaration(&mut self, _: &ExportFromDeclaration<'a>) {}
}
