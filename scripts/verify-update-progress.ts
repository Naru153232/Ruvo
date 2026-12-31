/**
 * `ruvo update` が道具を待つ間、経過を表示する作りであることを調べる。
 *
 * `node --experimental-strip-types scripts/verify-update-progress.ts`。通信はしない。
 */
import { readFileSync } from "node:fs";

/** 失敗したら、内容を付けて止める。 */
function expect(condition: boolean, message: string): void {
	if (!condition) {
		throw new Error(message);
	}
}

const source = readFileSync(new URL("../crates/ruvo-cli/src/package_manager.rs", import.meta.url), "utf8");

expect(source.includes("Progress::start()"), "待つ間の表示がありません");
console.log("ok");
