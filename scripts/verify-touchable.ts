// TouchableOpacity と TouchableHighlight が公開され、型と試験が通ることを確かめる。

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

/** `path` に `part` がなければ失敗する。 */
function expect(path: string, part: string): void {
	if (!readFileSync(path, "utf8").includes(part)) {
		throw new Error(`${path}: ${part} がありません`);
	}
}

expect("packages/ruvo/src/index.ts", 'from "ruvo/touchable"');
expect("packages/ruvo/package.json", '"./touchable"');
expect("crates/ruvo-compiler/src/sdk.rs", '"ruvo/touchable"');
expect("crates/ruvo-engine/src/css/default.css", ".ruvo-touchable-opacity");
execFileSync("npm", ["run", "--prefix", "packages/ruvo", "typecheck"], { stdio: "inherit" });
execFileSync("npm", ["test", "--prefix", "packages/ruvo"], { stdio: "inherit" });
console.log("touchable: ok");
