/**
 * RefreshView の表示を確かめる。引く操作は端末が必要なため行わない。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/refresh.md"));
	app.check();
	app.test("--expect", "0 回更新");
});
console.log("refresh の検証が通りました");
