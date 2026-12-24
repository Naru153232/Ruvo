// 重ねた部品のフォーカスと読み上げの閉じ込めを確かめる。

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

/** `path` に `part` がなければ失敗する。 */
function expect(path: string, part: string): void {
	if (!readFileSync(path, "utf8").includes(part)) {
		throw new Error(`${path}: ${part} がありません`);
	}
}

expect("packages/velix/src/overlay.ts", "data-velix-modal");
expect("crates/velix-engine/src/input.rs", "top_modal");
expect("crates/velix-engine/src/semantics.rs", "top_modal");
execFileSync("cargo", ["test", "-p", "velix-engine"], { stdio: "inherit" });
console.log("modal focus: ok");
