//! Marks up a user's source so that state survives when a module runs again.
//!
//! The changes are textual and never add a line, so line numbers stay true:
//! - `const count = state(0)` gets a key argument made of the variable's name
//!   (prefixed with the module id outside components);
//! - components (capitalised top-level functions) get `$$velix = "id#Name"`;
//! - the entry's default export is handed to the SDK to be shown.

use std::collections::HashSet;

use oxc::allocator::Allocator;
use oxc::ast::ast::{
    Argument, ArrowFunctionBody, BindingPattern, Declaration, ExportDefaultDeclarationKind, Expression,
    ImportDeclarationSpecifier, ModuleExportName, Statement, VariableDeclaration,
};
use oxc::parser::Parser;
use oxc::span::{GetSpan, SourceType, Span};

/// Name given to a default export that has none.
const ANONYMOUS: &str = "__velixApp";

/// 印を付けたソースを返す。構文エラーがあれば何も変えず、後段の診断に任せる。
pub(crate) fn mark(id: &str, source: &str, source_type: SourceType, entry: bool) -> String {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, source_type).parse();
    if !parsed.diagnostics.is_empty() {
        return source.to_string();
    }
    let body = &parsed.program.body;

    // Local names under which `state` and `useState` were imported.
    let mut hooks = HashSet::new();
    for statement in body {
        let Statement::ImportDeclaration(import) = statement else {
            continue;
        };
        if import.source.value.as_str() != Some("velix") {
            continue;
        }
        for specifier in import.specifiers.iter().flatten() {
            if let ImportDeclarationSpecifier::ImportSpecifier(named) = specifier
                && matches!(export_name(&named.imported), "state" | "useState")
            {
                hooks.insert(named.local.name.as_str());
            }
        }
    }

    let mut marker = Marker {
        id,
        source,
        hooks,
        edits: Vec::new(),
    };
    let mut default = None;
    for statement in body {
        match statement {
            Statement::VariableDeclaration(declaration) => marker.variables(declaration),
            Statement::FunctionDeclaration(function) => {
                if let (Some(name), Some(body)) = (&function.id, &function.body) {
                    marker.component(name.name.as_str(), function.span, &body.statements);
                }
            }
            Statement::ExportDeclaration(export) => match &export.declaration {
                Declaration::VariableDeclaration(declaration) => marker.variables(declaration),
                Declaration::FunctionDeclaration(function) => {
                    if let (Some(name), Some(body)) = (&function.id, &function.body) {
                        marker.component(name.name.as_str(), function.span, &body.statements);
                    }
                }
                _ => {}
            },
            Statement::ExportDefaultDeclaration(export) => match &export.declaration {
                ExportDefaultDeclarationKind::FunctionDeclaration(function) => {
                    let Some(body) = &function.body else { continue };
                    let name = match &function.id {
                        Some(name) => name.name.as_str(),
                        None => {
                            let params = function
                                .type_parameters
                                .as_ref()
                                .map_or(function.params.span, |t| t.span);
                            marker.insert(params.start, format!(" {ANONYMOUS}"));
                            ANONYMOUS
                        }
                    };
                    marker.component_body(&body.statements);
                    // A default export is a component whatever its name is.
                    marker.tag(name, function.span.end);
                    default = Some(name.to_string());
                }
                ExportDefaultDeclarationKind::ClassDeclaration(_)
                | ExportDefaultDeclarationKind::TSInterfaceDeclaration(_) => {}
                ExportDefaultDeclarationKind::Identifier(name) => {
                    default = Some(name.name.to_string())
                }
                expression => {
                    if entry {
                        let start = expression.span().start;
                        marker.replace(
                            Span::new(export.span.start, start),
                            format!("const {ANONYMOUS} = "),
                        );
                        marker.insert(export.span.end, format!(";export default {ANONYMOUS};"));
                        default = Some(ANONYMOUS.to_string());
                    }
                }
            },
            Statement::ExportNamedDeclaration(export) => {
                for specifier in &export.specifiers {
                    if export_name(&specifier.exported) == "default" {
                        default = Some(export_name(&specifier.local).to_string());
                    }
                }
            }
            _ => {}
        }
    }

    let mut marked = marker.apply();
    if entry && let Some(name) = default {
        marked.push_str(&format!(
            "\nimport {{ __velixStart }} from \"velix\";\n__velixStart({name}, {});\n",
            quote(id)
        ));
    }
    marked
}

fn export_name<'a>(name: &'a ModuleExportName) -> &'a str {
    match name {
        ModuleExportName::IdentifierName(name) => name.name.as_str(),
        ModuleExportName::IdentifierReference(name) => name.name.as_str(),
        ModuleExportName::StringLiteral(name) => name.value.as_str().unwrap_or_default(),
    }
}

/// A JavaScript string literal.
fn quote(text: &str) -> String {
    let escaped = text
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r");
    format!("\"{escaped}\"")
}

struct Marker<'s> {
    id: &'s str,
    source: &'s str,
    hooks: HashSet<&'s str>,
    /// `(start, end, text)` replacements of the source.
    edits: Vec<(usize, usize, String)>,
}

impl<'s> Marker<'s> {
    /// 指定位置に文字列を挿入する。
    fn insert(&mut self, at: u32, text: String) {
        self.edits.push((at as usize, at as usize, text));
    }

    /// 指定範囲を置き換える。
    fn replace(&mut self, span: Span, text: String) {
        self.edits
            .push((span.start as usize, span.end as usize, text));
    }

    /// 編集を後ろから順に適用する。
    fn apply(mut self) -> String {
        self.edits.sort_by_key(|edit| (edit.0, edit.1));
        let mut result = self.source.to_string();
        for (start, end, text) in self.edits.into_iter().rev() {
            result.replace_range(start..end, &text);
        }
        result
    }

    /// コンポーネントに識別子を付ける。
    fn tag(&mut self, name: &str, at: u32) {
        let value = quote(&format!("{}#{name}", self.id));
        self.insert(at, format!(";{name}.$$velix = {value};"));
    }

    /// 大文字で始まる関数はコンポーネントとして扱う。
    fn component(&mut self, name: &str, span: Span, body: &[Statement<'s>]) {
        if name.starts_with(|c: char| c.is_uppercase()) {
            self.component_body(body);
            self.tag(name, span.end);
        }
    }

    /// コンポーネント直下の state 宣言に変数名のキーを付ける。
    fn component_body(&mut self, body: &[Statement<'s>]) {
        for statement in body {
            if let Statement::VariableDeclaration(declaration) = statement {
                self.keys(declaration, "");
            }
        }
    }

    /// モジュール直下の変数宣言を調べる。
    fn variables(&mut self, declaration: &VariableDeclaration<'s>) {
        let prefix = format!("{}#", self.id);
        self.keys(declaration, &prefix);
        for declarator in &declaration.declarations {
            let BindingPattern::BindingIdentifier(name) = &declarator.id else {
                continue;
            };
            let statements = match &declarator.init {
                Some(Expression::ArrowFunctionExpression(arrow)) => match &arrow.body {
                    ArrowFunctionBody::FunctionBody(body) => &body.statements[..],
                    // `() => <View/>` declares no state.
                    _ => &[],
                },
                Some(Expression::FunctionExpression(function)) => match &function.body {
                    Some(body) => &body.statements[..],
                    None => continue,
                },
                _ => continue,
            };
            self.component(name.name.as_str(), declaration.span, statements);
        }
    }

    /// `state(...)` / `useState(...)` の呼び出しへキー引数を足す。
    fn keys(&mut self, declaration: &VariableDeclaration<'s>, prefix: &str) {
        for declarator in &declaration.declarations {
            let Some(Expression::CallExpression(call)) = &declarator.init else {
                continue;
            };
            let Expression::Identifier(callee) = &call.callee else {
                continue;
            };
            if !self.hooks.contains(callee.name.as_str()) || call.arguments.len() > 1 {
                continue;
            }
            let name = match &declarator.id {
                BindingPattern::BindingIdentifier(name) => name.name.as_str(),
                BindingPattern::ArrayPattern(array) => match array.elements.first() {
                    Some(Some(BindingPattern::BindingIdentifier(name))) => name.name.as_str(),
                    _ => continue,
                },
                _ => continue,
            };
            let key = quote(&format!("{prefix}{name}"));
            match call.arguments.first().map(Argument::span) {
                Some(argument) => self.insert(argument.end, format!(", {key}")),
                // Before the closing parenthesis of `state()`.
                None => self.insert(call.span.end - 1, format!("undefined, {key}")),
            }
        }
    }
}
