/**
 * アプリを終了しても `ruvo dev` が待ち、開き直した iOS アプリがつながる作りかを調べる。
 *
 * `node --experimental-strip-types scripts/verify-dev-reopen.ts`。通信はしない。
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

const dev = read("crates/ruvo-cli/src/dev.rs");

expect(dev.includes("reap(&mut apps, &mut failure, &stop, keys.is_some())"), "終了したアプリを待ちません");
expect(dev.includes("rebuild(&mut state, source, entry, &mut server, false)"), "開き直しで再コンパイルしません");
expect(read("crates/ruvo-shell-ios/src/ios/mod.rs").includes("resume::restore()"), "接続情報を戻しません");
expect(read("crates/ruvo-shell-ios/src/ios/startup.rs").includes("show_welcome"), "ロゴ入りの案内を出しません");
console.log("ok");
