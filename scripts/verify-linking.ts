/**
 * Linking の公開名と型、押下の処理を確かめる。実際には開かない。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/linking.md"));
	app.check();
	app.test("--expect", "開く");
});
console.log("linking の検証が通りました");
