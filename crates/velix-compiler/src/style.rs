//! CSS を検査する。本格的な解釈は Engine が行うので、ソースはそのまま送る。

use lightningcss::rules::CssRule;
use lightningcss::stylesheet::{ParserOptions, StyleSheet};

use crate::{Diagnostic, diagnostics};

/// CSS の構文と未対応の規則を調べる。
pub(crate) fn check(id: &str, source: &str) -> Result<(), Diagnostic> {
	let sheet = StyleSheet::parse(source, ParserOptions::default()).map_err(|error| {
		let message = format!("invalid CSS: {}", error.kind);
		match error.loc {
			Some(loc) => Diagnostic {
				file: id.to_string(),
				message,
				line: Some(loc.line + 1),
				column: Some(loc.column),
			},
			None => diagnostics::whole_file(id, message),
		}
	})?;
	for rule in &sheet.rules.0 {
		if let CssRule::Import(import) = rule {
			return Err(Diagnostic {
				file: id.to_string(),
				message: "@import is not supported yet; import the file from TypeScript"
					.to_string(),
				line: Some(import.loc.line + 1),
				column: Some(import.loc.column),
			});
		}
	}
	Ok(())
}
