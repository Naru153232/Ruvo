/**
 * GlassContainer の例が使えることを確かめる。つながり方は端末とブラウザでの確認が必要。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/glass-container.md"));
	app.check();
});
console.log("GlassContainer の検証が通りました");
