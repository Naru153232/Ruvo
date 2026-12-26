/**
 * GlassPanel が、OS の部品のない環境で GlassView として表示されることを確かめる。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	// 押せる板は中の文字が1つのボタン名にまとまるので、onTap を外して文字を確かめる。
	app.write(snippet("docs/use/glass-panel.md").replace(/^.*onTap=.*\n/m, ""));
	app.check();
	app.test("--expect", "ガラスの板", "--expect", "押すと反応します");
});
console.log("GlassPanel の検証が通りました");
