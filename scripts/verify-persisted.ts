/**
 * persisted の値の読み込みと更新を確かめる。保存先のない環境でも動く。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/persisted.md"));
	app.check();
	app.test("--expect", "0", "--press", "増やす", "--expect", "1");
});
console.log("persisted の検証が通りました");
