/**
 * state、computed、effect、batch、useState が、画面の表示へ反映されることを確かめる。
 */
import { withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(`/** 計算値が変わらない更新では、副作用を実行し直さない。 */
import { Button, Text, View, batch, computed, effect, state, useState } from "velix";

const count = state(0);
const label = state("");
const large = computed(() => count.value >= 2);
let runs = 0;

effect(() => {
	const size = large.value ? "大" : "小";

	runs++;
	label.value = \`\${size} \${runs}\`;
});

/** 部品ごとの状態は、外の状態が変わっても保つ。 */
function Local() {
	const [value, setValue] = useState(0);

	return <Button onPress={() => setValue((now) => now + 1)}>{\`内側 \${value}\`}</Button>;
}

/** 二つの更新は一度にまとめる。 */
export default function App() {
	const add = () => batch(() => {
		count.value++;
		count.value++;
	});

	return (
		<View>
			<Text>{label.value}</Text>
			<Text>{\`合計 \${count.value}\`}</Text>
			<Button onPress={() => count.value++}>一つ増やす</Button>
			<Button onPress={add}>二つ増やす</Button>
			<Local />
		</View>
	);
}
`);
	app.test("--expect", "小 1", "--press", "一つ増やす", "--expect", "小 1");
	app.test("--press", "二つ増やす", "--expect", "大 2", "--expect", "合計 2");
	app.test("--press", "内側 0", "--press", "一つ増やす", "--expect", "内側 1");
});
console.log("状態の更新の検証が通りました");
