/**
 * ErrorBoundary が描画の例外を受け止め、reset で子を作り直すことを確かめる。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/error-boundary.md"));
	app.check();
	app.test("--press", "壊す", "--expect", "表示できませんでした");
	app.test("--press", "壊す", "--press", "やり直す", "--expect", "壊す");
});
console.log("error-boundary の検証が通りました");
