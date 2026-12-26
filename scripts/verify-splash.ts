/**
 * 起動画面の説明のコードが、型検査を通り、読み込み後の画面に切り替わることを確かめる。
 * `render` を呼ぶ `src/index.ts` から始まることと、アプリ名の既定の表示も調べる。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/splash.md"));
	app.check();
	app.test("--expect", "ホーム");

	app.write(`import { SplashView } from "ruvo";

export default function App() {
	return <SplashView />;
}
`);
	app.check();
	app.test("--expect", "app");
});
console.log("起動画面の検証が通りました");
