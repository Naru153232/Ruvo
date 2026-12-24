/**
 * BottomTabs (velix/bottom-tabs) と Router の連携を確かめる。見た目は端末での確認が必要。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/bottom-tabs.md"));
	app.check();
	app.test("--expect", "ホーム", "--press", "設定", "--expect", "設定");
});
console.log("BottomTabs の検証が通りました");
