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
	expect("packages/ruvo/src/core/references.ts", `"${name}"`);
	expect("crates/ruvo-engine/src/engine.rs", `"${name}" => Command::`);
}

execFileSync("npm", ["run", "--prefix", "packages/ruvo", "typecheck"], { stdio: "inherit" });
execFileSync("cargo", ["test", "-p", "ruvo-engine"], { stdio: "inherit" });
console.log("ref: ok");
