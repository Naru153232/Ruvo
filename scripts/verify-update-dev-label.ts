/**
 * `ruvo update` の表示に、開発版の番号を付ける作りであることを調べる。
 *
 * `node --experimental-strip-types scripts/verify-update-dev-label.ts`。通信はしない。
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

expect(read("crates/ruvo-cli/src/project.rs").includes('println!("{line}{development}")'), "ruvo の行に開発版の番号が付きません");
expect(read("crates/ruvo-cli/src/upgrade.rs").includes("→ {new} ({dev})"), "CLI の行に開発版の番号が付きません");
console.log("ok");
