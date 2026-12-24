/**
 * confirmDialog の答えと showToast の表示を確かめる。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/feedback.md"));
	app.check();
	app.test("--press", "削除", "--expect", "削除しますか");
	app.test("--press", "削除", "--press", "キャンセル");
});
console.log("feedback の検証が通りました");
