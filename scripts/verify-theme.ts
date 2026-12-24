/**
 * createTheme の配色の切り替えを確かめる。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/theme.md"));
	app.check();
	app.test("--expect", "本文", "--press", "暗くする", "--expect", "本文");
});
console.log("theme の検証が通りました");
