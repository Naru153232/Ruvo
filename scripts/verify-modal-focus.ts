// 重ねた部品のフォーカスと読み上げの閉じ込めを確かめる。

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

/** `path` に `part` がなければ失敗する。 */
function expect(path: string, part: string): void {
	if (!readFileSync(path, "utf8").includes(part)) {
		throw new Error(`${path}: ${part} がありません`);
	}
}

expect("packages/ruvo/src/components/overlay.ts", "data-ruvo-modal");
expect("crates/ruvo-engine/src/input/keyboard.rs", "top_modal");
expect("crates/ruvo-engine/src/semantics.rs", "top_modal");
execFileSync("cargo", ["test", "-p", "ruvo-engine"], { stdio: "inherit" });
console.log("modal focus: ok");
