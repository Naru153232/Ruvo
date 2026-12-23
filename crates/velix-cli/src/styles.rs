//! Engine が読めない CSS を、端末やブラウザのログを開かなくても分かるように表示する。

use velix_engine::css::sheet::parse_sheet;
use velix_protocol::Style;

/// Engine と同じ読み取りで警告を集める。コンパイラは行を保つので、行番号は元のファイルと一致する。
pub fn warnings(styles: &[Style]) -> Vec<String> {
	styles
		.iter()
		.flat_map(|style| {
			parse_sheet(&style.css)
				.warnings
				.into_iter()
				.map(move |w| format!("警告 {}:{} {}", style.id, w.line, w.message))
		})
		.collect()
}

/// 標準出力は JSON に使うので、標準エラーに出す。
pub fn report(styles: &[Style]) {
	for line in warnings(styles) {
		eprintln!("{line}");
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// 読める宣言では何も出さず、読めない宣言はファイルと行を示す。
	#[test]
	fn points_at_unsupported_declaration() {
		let style = |css: &str| Style {
			id: "src/App.css".into(),
			css: css.into(),
		};

		assert!(warnings(&[style("text { color: red; }")]).is_empty());
		let found = warnings(&[style("text {\n\tfloat: left;\n}")]);

		assert_eq!(found.len(), 1);
		assert!(found[0].starts_with("警告 src/App.css:2 "), "{found:?}");
	}
}
