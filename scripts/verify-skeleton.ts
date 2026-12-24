/**
 * Skeleton を含む画面が、読み込み後に内容へ切り替わることを確かめる。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/skeleton.md"));
	app.check();
	app.test("--expect", "本文");
});
console.log("skeleton の検証が通りました");
