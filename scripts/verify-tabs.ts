/**
 * BottomTab と Tab の説明のコードが、型検査を通り画面に表示されることを確かめる。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/bottom-tab.md"));
	app.check();
	app.test("--press", "通知 3", "--expect", "通知の内容");
	app.write(snippet("docs/use/tab.md"));
	app.check();
	app.test("--press", "人気", "--expect", "人気の内容");
});
console.log("タブの部品の検証が通りました");
