//! Compiles one TS/TSX/JS/JSX file to an ES module.

use std::path::{Path, PathBuf};

use oxc::allocator::Allocator;
use oxc::ast::ast::{ImportExpression, Program, Statement, StringLiteral};
use oxc::ast_visit::Visit;
use oxc::codegen::{Codegen, CodegenOptions};
use oxc::diagnostics::OxcDiagnostic;
use oxc::parser::Parser;
use oxc::semantic::SemanticBuilder;
use oxc::span::SourceType;
use oxc::transformer::{TransformOptions, Transformer};

use crate::resolve::{self, is_css, resolve};
use crate::{Diagnostic, diagnostics, keys};

pub(crate) struct Import {
    pub specifier: String,
    pub id: String,
}

pub(crate) struct Script {
    pub code: String,
    pub map: Option<String>,
    /// In source order, stylesheets included.
    pub imports: Vec<Import>,
}

pub(crate) fn compile(root: &Path, id: &str, source: &str) -> Result<Script, Vec<Diagnostic>> {
    compile_as(root, id, source, false)
}

/// `entry` marks the module whose default export is the app.
pub(crate) fn compile_as(
    root: &Path,
    id: &str,
    original: &str,
    entry: bool,
) -> Result<Script, Vec<Diagnostic>> {
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(id)
        .map_err(|e| vec![diagnostics::whole_file(id, e.to_string())])?
        .with_module(true);
    // The SDK itself is not marked up.
    let marked = if resolve::SDK_IDS.contains(&id) || root.as_os_str().is_empty() {
        original.to_string()
    } else {
        keys::mark(id, original, source_type, entry)
    };
    let source = marked.as_str();

    let fail = |errors: &[OxcDiagnostic]| -> Vec<Diagnostic> {
        errors
            .iter()
            .map(|e| match e.labels.iter().next() {
                Some(label) => {
                    diagnostics::at(id, source, label.offset() as usize, e.message.to_string())
                }
                None => diagnostics::whole_file(id, e.message.to_string()),
            })
            .collect()
    };

    let parsed = Parser::new(&allocator, source, source_type).parse();
    if !parsed.diagnostics.is_empty() {
        return Err(fail(&parsed.diagnostics));
    }
    let mut program = parsed.program;

    let semantic = SemanticBuilder::new()
        .with_check_syntax_error(true)
        .with_enum_eval(true)
        .build(&program);
    if !semantic.diagnostics.is_empty() {
        return Err(fail(&semantic.diagnostics));
    }
    let scoping = semantic.semantic.into_scoping();

    let mut options = TransformOptions::default();
    options.jsx.import_source = Some("velix".to_string());
    let transformed = Transformer::new(&allocator, Path::new(id), &options)
        .build_with_scoping(scoping, &mut program);
    if !transformed.diagnostics.is_empty() {
        return Err(fail(&transformed.diagnostics));
    }

    let imports = rewrite_imports(&allocator, root, id, source, &mut program)?;

    let generated = Codegen::new()
        .with_options(CodegenOptions {
            source_map_path: Some(PathBuf::from(id)),
            ..CodegenOptions::default()
        })
        .build(&program);

    Ok(Script {
        code: generated.code,
        map: generated.map.map(|map| map.to_json_string()),
        imports,
    })
}

/// Replaces every import specifier with the id it refers to and drops the
/// imports of stylesheets, which are sent separately.
fn rewrite_imports<'a>(
    allocator: &'a Allocator,
    root: &Path,
    id: &str,
    source: &str,
    program: &mut Program<'a>,
) -> Result<Vec<Import>, Vec<Diagnostic>> {
    let mut errors = Vec::new();

    let mut dynamic = DynamicImports(Vec::new());
    dynamic.visit_program(program);
    for offset in dynamic.0 {
        errors.push(diagnostics::at(
            id,
            source,
            offset,
            "dynamic import() is not supported yet",
        ));
    }

    let mut imports = Vec::new();
    let mut rewrite = |literal: &mut StringLiteral<'a>| -> Option<String> {
        // A specifier with a lone surrogate cannot name a file anyway.
        let specifier = literal.value.as_str().unwrap_or_default().to_string();
        match resolve(root, id, &specifier) {
            Ok(target) => {
                literal.value = allocator.alloc_str(&target).into();
                literal.raw = None;
                imports.push(Import {
                    specifier,
                    id: target.clone(),
                });
                Some(target)
            }
            Err(message) => {
                errors.push(diagnostics::at(
                    id,
                    source,
                    literal.span.start as usize,
                    message,
                ));
                None
            }
        }
    };

    let mut css_bindings = Vec::new();
    program.body.retain_mut(|statement| match statement {
        Statement::ImportDeclaration(import) => {
            let offset = import.source.span.start as usize;
            let bound = import.specifiers.as_ref().is_some_and(|s| !s.is_empty());
            match rewrite(&mut import.source) {
                Some(target) if is_css(&target) => {
                    if bound {
                        css_bindings.push(offset);
                    }
                    false
                }
                _ => true,
            }
        }
        Statement::ExportAllDeclaration(export) => {
            rewrite(&mut export.source);
            true
        }
        Statement::ExportFromDeclaration(export) => {
            rewrite(&mut export.source);
            true
        }
        _ => true,
    });
    for offset in css_bindings {
        errors.push(diagnostics::at(
            id,
            source,
            offset,
            "CSS modules are not supported yet; write `import \"./file.css\"`",
        ));
    }

    if errors.is_empty() {
        Ok(imports)
    } else {
        Err(errors)
    }
}

struct DynamicImports(Vec<usize>);

impl<'a> Visit<'a> for DynamicImports {
    fn visit_import_expression(&mut self, expression: &ImportExpression<'a>) {
        self.0.push(expression.span.start as usize);
    }
}
