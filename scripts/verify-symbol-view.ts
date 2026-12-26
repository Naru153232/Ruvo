/**
 * SymbolView の説明のコードが、型検査を通り、OS の絵柄がない環境で表示できることを確かめる。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/symbol-view.md"));
	app.check();
	app.test("--expect", "ホーム");
});
console.log("SymbolView の検証が通りました");
