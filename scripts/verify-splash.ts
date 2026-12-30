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

	// 消える動きを `none` にすると、すぐに取り除いて `onDismiss` を呼ぶ。
	app.write(`import { SplashView, Text, View, state, useEffect } from "ruvo";

export default function App() {
	const ready = state(false);
	const gone = state(false);

	useEffect(() => {
		ready.value = true;
	}, []);

	return (
		<View>
			<Text>{gone.value ? "消えた" : "表示中"}</Text>
			<SplashView
				visible={!ready.value}
				animation="fade"
				exit="none"
				duration={50}
				onDismiss={() => (gone.value = true)}
			/>
		</View>
	);
}
`);
	app.check();
	app.test("--expect", "消えた");
});
console.log("起動画面の検証が通りました");
