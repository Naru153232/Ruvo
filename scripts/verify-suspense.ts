/**
 * Suspense と createResource の読み込み、読み直しを確かめる。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/suspense.md"));
	app.check();
	app.test("--expect", "利用者1");
	app.test("--press", "読み直す", "--expect", "利用者1");
});
console.log("suspense の検証が通りました");
