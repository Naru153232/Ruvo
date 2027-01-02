/**
 * React Native 互換の `Animated` を使う生成直後のプロジェクトで、動きの開始まで確かめる。
 * 使い方: node --experimental-strip-types scripts/verify-rn-animated.ts
 */
import assert from "node:assert/strict";
import { withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(`/** ボタンで透明度の動きを始める。 */
import { Button, Text, View } from "ruvo";
import { Animated, useAnimatedValue } from "ruvo/rn-animated";

export default function App() {
	const opacity = useAnimatedValue(0);

	return (
		<View>
			<Button onPress={() => Animated.loop(Animated.timing(opacity, { toValue: 1 })).start()}>開始</Button>
			<Animated.View style={{ opacity }}><Text>点滅</Text></Animated.View>
		</View>
	);
}
`);
	app.test("--press", "開始", "--expect", "点滅");
	assert(app.modules().includes("ruvo/rn-animated"));
	assert(app.modules().includes("ruvo/animation"));
});
