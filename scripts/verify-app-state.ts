/**
 * AppState の公開名と型を確かめる。手前と背景の切り替えはホストの通知が必要なため、実行しない。
 */
import { withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(`/** 現在の状態を表示する。 */
import { Text, View } from "velix";
import { AppState } from "velix/device";

export default function App() {
	return (
		<View>
			<Text>{AppState.current}</Text>
		</View>
	);
}
`);
	app.check();
	app.test("--expect", "active");
});
console.log("AppState の検証が通りました");
