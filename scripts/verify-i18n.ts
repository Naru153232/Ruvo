/**
 * createI18n の置き換え、単数形、言語の切り替えを確かめる。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/i18n.md"));
	app.check();
	app.test("--expect", "こんにちは、Soraさん", "--expect", "1 件");
	app.test("--press", "English", "--expect", "Hello, Sora", "--expect", "1 item");
});
console.log("i18n の検証が通りました");
