/**
 * `Animated` の出し入れを、生成直後のプロジェクトで操作して確かめる。
 * 使い方: node --experimental-strip-types scripts/verify-animated.ts
 */
import assert from "node:assert/strict";
import { withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(`/** ボタンで文を出し入れする。 */
import { Animated, Button, Text, View, state } from "ruvo";

const open = state(false);

export default function App() {
	return (
		<View>
			<Button onPress={() => (open.value = !open.value)}>切り替え</Button>
			<Animated visible={open.value} animation="pop" exit="fade">
				<Text>お知らせ</Text>
			</Animated>
			<Animated effect="shake" repeat={1}><Text>揺れる</Text></Animated>
		</View>
	);
}
`);
	app.test("--expect", "揺れる");
	app.test("--press", "切り替え", "--expect", "お知らせ");
	assert(app.modules().includes("ruvo/animated"));
});
