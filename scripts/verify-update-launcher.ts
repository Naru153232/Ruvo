/**
 * npm の起動役が `update` でも CLI を新しくする設定であることと、クローンから入れた本体が
 * `update` の前に自分を新しくする呼び出しがあることを調べる。
 *
 * `node --experimental-strip-types scripts/verify-update-launcher.ts`。通信はしない。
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

const updating = read("packages/ruvo/bin/ruvo.mjs").match(/const UPDATING = \[(.*)\];/)?.[1] ?? "";

expect(updating.includes('"update"'), "起動役が update で CLI を更新しません");
expect(read("crates/ruvo-cli/src/main.rs").includes("upgrade::before_update(&source)"), "本体が update の前に自分を更新しません");
console.log("ok");
