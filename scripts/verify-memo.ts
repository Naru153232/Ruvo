// useCallback と memo で子の再評価が省かれることを確かめる。

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

/** `path` に `part` がなければ失敗する。 */
function expect(path: string, part: string): void {
	if (!readFileSync(path, "utf8").includes(part)) {
		throw new Error(`${path}: ${part} がありません`);
	}
}

expect("packages/velix/src/jsx-runtime.ts", "$$memo");
expect("packages/velix/src/render.ts", "unchanged(");
execFileSync("npm", ["run", "--prefix", "packages/velix", "typecheck"], { stdio: "inherit" });
execFileSync("npm", ["test", "--prefix", "packages/velix"], { stdio: "inherit" });
console.log("memo: ok");
