/**
 * 依存配列のない useEffect が、読んだ state と属性の変化だけで再実行されることと、
 * 計算結果が同じ部品を描き直さないことを確かめる。
 *
 * 使い方: node scripts/verify-auto-tracking.ts
 */
import { withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(`/** 自動追跡の確認用の画面。 */
import { Button, Text, View, computed, state, useEffect, useState } from "ruvo";

const outside = state(0);
const large = computed(() => outside.value >= 2);
const log = state("");
// 副作用の中で log を読むと、書くたびに自分が再実行される。履歴は普通の変数に持つ。
let history = "";
let renders = 0;

/** 属性と useState の値を読む副作用。 */
function Child(props: { name: string }) {
	const [local, setLocal] = useState(0);

	useEffect(() => {
		log.value = history += \`[\${props.name} \${local}]\`;
	});

	return <Button onPress={() => setLocal((now) => now + 1)}>内側</Button>;
}

/** 計算値だけを読むため、結果が変わるまで描き直さない。 */
function Size() {
	renders++;

	return <Text>{\`\${large.value ? "大" : "小"} 描画 \${renders}\`}</Text>;
}

/** state を読むだけの副作用。 */
export default function App() {
	const name = state("a");

	useEffect(() => {
		log.value = history += \`(\${outside.value})\`;
	});

	return (
		<View>
			<Text>{log.value}</Text>
			<Size />
			<Button onPress={() => outside.value++}>外</Button>
			<Button onPress={() => (name.value = "b")}>名前</Button>
			<Child name={name.value} />
		</View>
	);
}
`);
	// React と同じく、子の副作用が親より先に実行される。
	app.test("--expect", "[a 0](0)", "--press", "内側", "--expect", "[a 0](0)[a 1]");
	app.test("--press", "外", "--expect", "[a 0](0)(1)", "--expect", "小 描画 1");
	app.test("--press", "外", "--press", "外", "--expect", "大 描画 2");
	app.test("--press", "名前", "--expect", "[a 0](0)[b 0]");
});
console.log("自動追跡の検証が通りました");
