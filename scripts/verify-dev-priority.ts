/**
 * 開発版の本体を、npm の起動役と `ruvo` の統合が常に優先する作りであることを調べる。
 *
 * `node --experimental-strip-types scripts/verify-dev-priority.ts`。通信はしない。
 */
import { readFileSync } from "node:fs";

/** リポジトリのファイルを読む。 */
function read(path: string): string {
	return readFileSync(new URL(`../${path}`, import.meta.url), "utf8");
}

/** 失敗したら、内容を付けて止める。 */
function expect(condition: boolean, message: string): void {
	if (!condition) {
		throw new Error(message);
	}
}

expect(read("packages/ruvo/bin/ruvo.mjs").includes("const updated = development ? false"), "起動役が開発版を優先しません");
expect(read("crates/ruvo-cli/src/consolidate.rs").includes('printed.contains("(dev")'), "統合が開発版を見分けません");
console.log("ok");
