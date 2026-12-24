// ref の操作（SDK の送信と Engine の受け取り）を確かめる。

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

/** `path` に `part` がなければ失敗する。 */
function expect(path: string, part: string): void {
	if (!readFileSync(path, "utf8").includes(part)) {
		throw new Error(`${path}: ${part} がありません`);
	}
}

for (const name of ["focus", "blur", "scrollTo", "scrollToEnd"]) {
	expect("packages/velix/src/render.ts", `"${name}"`);
	expect("crates/velix-engine/src/engine.rs", `"${name}" => Command::`);
}

execFileSync("npm", ["run", "--prefix", "packages/velix", "typecheck"], { stdio: "inherit" });
execFileSync("cargo", ["test", "-p", "velix-engine"], { stdio: "inherit" });
console.log("ref: ok");
