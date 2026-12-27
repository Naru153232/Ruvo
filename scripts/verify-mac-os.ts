/**
 * macOS だけの機能のガイドの例が型検査を通り、ほかの OS でも止まらずに表示できることを確かめる。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/mac-os.md"));
	app.check();
	app.test("--expect", "一覧");
});
console.log("macOS だけの機能の検証が通りました");
