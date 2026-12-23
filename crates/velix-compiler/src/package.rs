//! アプリを自己完結した関数の一覧にまとめる。配布用 JS は文字列評価に依存しない。

use crate::UpdateSet;

const RUNTIME: &str = include_str!("../../velix-engine/src/bootstrap.js");
const LOADER: &str = include_str!("../../velix-engine/src/package.js");

impl UpdateSet {
	/// 全変換したアプリのコードをまとめる。開発専用ローダーとソースマップは含めない。
	pub fn bundle(&self) -> serde_json::Result<String> {
		let mut output = String::from("(() => {\n\"use strict\";\n");
		output.push_str(RUNTIME);
		output.push_str(LOADER);
		output.push_str("installPackage(");
		output.push_str(&serde_json::to_string(&self.entry)?);
		output.push_str(", [\n");
		for module in &self.modules {
			output.push('[');
			output.push_str(&serde_json::to_string(&module.id)?);
			output.push_str(", function(__import, __export, __exportStar, __importAsync) {\n");
			output.push_str(&module.code);
			output.push_str("\n}],\n");
		}
		output.push_str("]);\n})();\n");
		Ok(output)
	}
}
