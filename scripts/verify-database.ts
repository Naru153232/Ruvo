/**
 * openDatabase の追加と件数を確かめる。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/database.md"));
	app.check();
	app.test("--expect", "残り 0 件");
	app.test("--press", "追加", "--expect", "追加");
});
console.log("database の検証が通りました");
