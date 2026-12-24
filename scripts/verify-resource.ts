/**
 * useResource の読み込みと読み直しを確かめる。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/resource.md"));
	app.check();
	app.test("--expect", "Sora");
	app.test("--press", "読み直す", "--expect", "Sora");
});
console.log("resource の検証が通りました");
