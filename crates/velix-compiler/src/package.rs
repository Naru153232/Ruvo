//! 自己完結した関数にまとめ、配布用 JS から開発サーバーと動的評価を除く。

use std::collections::{HashMap, HashSet};

use oxc::allocator::Allocator;
use oxc::ast::ast::{CallExpression, Expression};
use oxc::ast_visit::{Visit, walk};
use oxc::codegen::{Codegen, CodegenOptions};
use oxc::parser::Parser;
use oxc::span::SourceType;

use crate::{AppBundle, Diagnostics, NativeFeatures, UpdateSet, diagnostics};

const RUNTIME: &str = include_str!("../../velix-engine/src/bootstrap.js");
const LOADER: &str = include_str!("../../velix-engine/src/package.js");

impl UpdateSet {
	/// 通常の配布用設定でコードを生成する。
	pub fn bundle(&self) -> Result<String, Diagnostics> {
		self.bundle_with_options(true, true)
	}

	/// 到達しないモジュールの除去と JS の圧縮を独立に指定する。ソースマップは出力しない。
	pub fn bundle_with_options(
		&self,
		tree_shaking: bool,
		minify: bool,
	) -> Result<String, Diagnostics> {
		Ok(self.package(tree_shaking, minify)?.code)
	}

	/// 出力する SDK モジュールと同じ走査で配布用ホストの機能を決める。
	pub fn package(&self, tree_shaking: bool, minify: bool) -> Result<AppBundle, Diagnostics> {
		let mut features = NativeFeatures::default();
		let mut output = String::from("(() => {\n\"use strict\";\n");
		output.push_str(RUNTIME);
		output.push_str(LOADER);
		output.push_str("installPackage(");
		output.push_str(&crate::module::quote(&self.entry));
		output.push_str(", [\n");
		let keep = tree_shaking.then(|| self.reachable()).flatten();
		for module in &self.modules {
			if keep.as_ref().is_some_and(|ids| !ids.contains(&module.id)) {
				continue;
			}
			features.storage |= module.id == "velix/storage";
			features.files |= module.id == "velix/files";
			features.haptics |= module.id == "velix/haptics";
			features.notifications |= module.id == "velix/notifications";
			features.camera |= module.id == "velix/camera";
			output.push('[');
			output.push_str(&crate::module::quote(&module.id));
			output.push_str(", function(__import, __export, __exportStar, __importAsync) {\n");
			output.push_str(&module.code);
			output.push_str("\n}],\n");
		}
		output.push_str("]);\n})();\n");
		let allocator = Allocator::default();
		let parsed = Parser::new(&allocator, &output, SourceType::mjs()).parse();
		if let Some(error) = parsed.diagnostics.first() {
			let offset = error.labels.iter().next().map_or(0, |l| l.offset()) as usize;
			return Err(Diagnostics(vec![diagnostics::at(
				"application.js",
				&output,
				offset,
				error.message.to_string(),
			)]));
		}
		let code = if minify {
			Codegen::new()
				.with_options(CodegenOptions::minify())
				.build(&parsed.program)
				.code
		} else {
			output
		};
		Ok(AppBundle { code, features })
	}

	/// エントリから静的・動的 import をたどる。解析できない場合は安全側に倒して全件残す。
	fn reachable(&self) -> Option<HashSet<String>> {
		let by_id: HashMap<_, _> = self.modules.iter().map(|m| (&m.id, &m.code)).collect();
		let mut seen = HashSet::new();
		let mut imports = Imports {
			pending: vec![self.entry.clone()],
			unknown: false,
		};
		while let Some(id) = imports.pending.pop() {
			if seen.contains(&id) {
				continue;
			}
			let code = by_id.get(&id)?;
			seen.insert(id);
			let allocator = Allocator::default();
			let parsed = Parser::new(&allocator, code, SourceType::mjs()).parse();
			if !parsed.diagnostics.is_empty() {
				return None;
			}
			imports.visit_program(&parsed.program);
			if imports.unknown {
				return None;
			}
		}
		Some(seen)
	}
}

struct Imports {
	pending: Vec<String>,
	unknown: bool,
}

impl<'a> Visit<'a> for Imports {
	/// 変換済みの import は必ずモジュール ID を直接渡す。副作用だけの依存も含める。
	fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
		if let Expression::Identifier(name) = &call.callee
			&& matches!(name.name.as_str(), "__import" | "__importAsync")
		{
			if let Some(Expression::StringLiteral(value)) =
				call.arguments.first().and_then(|arg| arg.as_expression())
				&& let Some(id) = value.value.as_str()
			{
				self.pending.push(id.to_string());
			} else {
				self.unknown = true;
			}
		}
		walk::walk_call_expression(self, call);
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::Module;

	/// 循環、遅延 import と副作用だけの依存を残し、到達不能なモジュールだけ除く。
	#[test]
	fn prune_and_compress_independently() {
		let mut files = UpdateSet {
			entry: "main".into(),
			..UpdateSet::default()
		};
		for (id, code) in [
			(
				"main",
				"__import('a'); const later = () => __importAsync('b');",
			),
			("a", "__import('main');"),
			("b", "globalThis.ran = true;"),
			("unused", "globalThis.unused = true;"),
		] {
			files.modules.push(Module {
				id: id.into(),
				code: code.into(),
				map: None,
			});
		}
		let readable = files.bundle_with_options(true, false).unwrap();
		assert!(!readable.contains("unused"));
		assert!(readable.contains("globalThis.ran"));
		assert!(
			files
				.bundle_with_options(false, true)
				.unwrap()
				.contains("unused")
		);
		assert!(files.bundle().unwrap().len() < readable.len());
		files.modules[0].code = "__import(getName())".into();
		assert!(files.bundle().unwrap().contains("unused"));
	}
}
