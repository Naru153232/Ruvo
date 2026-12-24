/**
 * 仕様書12章の UI 部品を、生成直後のプロジェクトで操作して確かめる。
 * 押下で探せるのはボタンだけなので、ほかの部品は大きさを CSS で固定して座標で押す。
 */
import assert from "node:assert/strict";
import { snippet, withApp } from "./lib/app-test.ts";

/** 左上から順に、幅 200px、高さ 40px の操作先が並ぶようにする。 */
const css = `.root { align-items: flex-start; gap: 0; padding: 0; }
.velix-checkbox, .velix-radio, .velix-switch, .velix-slider {
	width: 200px; height: 40px; margin: 0; padding: 0;
}
.velix-tab-list { flex-direction: row; gap: 0; padding: 0; }
.velix-tab { width: 200px; height: 40px; margin: 0; }
`;

withApp((app) => {
	app.write(`/** 切り替えの部品を上から順に並べる。 */
import { Checkbox, Radio, Switch, Text, View, state } from "velix";

const agreed = state(false);
const chosen = state(false);
const enabled = state(false);

/** 現在の状態を文字でも表示する。 */
export default function App() {
	return (
		<View className="root">
			<Checkbox checked={agreed.value} onChange={(next) => (agreed.value = next)} />
			<Radio checked={chosen.value} onChange={(next) => (chosen.value = next)} />
			<Switch checked={enabled.value} onChange={(next) => (enabled.value = next)} />
			<Text>{\`\${agreed.value} \${chosen.value} \${enabled.value}\`}</Text>
		</View>
	);
}
`, css);
	app.test("--tap", "100,20", "--expect", "true false false");
	app.test("--tap", "100,20", "--tap", "100,20", "--expect", "false false false");
	app.test("--tap", "100,60", "--tap", "100,60", "--expect", "false true false");
	app.test("--tap", "100,100", "--expect", "false false true");

	app.write(`/** スライダーと進み具合を表示する。 */
import { Progress, Slider, Spinner, Text, View, state } from "velix";

const volume = state(0);

/** 選んだ値を文字でも表示する。 */
export default function App() {
	return (
		<View className="root">
			<Slider aria-label="音量" step={10} value={volume.value}
				onChange={(next) => (volume.value = next)} />
			<Text>{\`音量 \${volume.value}\`}</Text>
			<Progress value={3} max={10} aria-label="送信" />
			<Spinner aria-label="読み込み中" />
		</View>
	);
}
`, css);
	app.test("--tap", "100,20", "--expect", "音量 50", "--expect", "送信");

	app.write(`/** 見出しで内容を切り替える。 */
import { Tabs, Text, View, state } from "velix";

const tab = state("home");

/** 選んでいる内容だけを子に渡す。 */
export default function App() {
	return (
		<View className="root">
			<Tabs
				items={[{ value: "home", label: "ホーム" }, { value: "set", label: "設定" }]}
				value={tab.value}
				onChange={(next) => (tab.value = next)}
			>
				<Text>{\`表示 \${tab.value}\`}</Text>
			</Tabs>
		</View>
	);
}
`, css);
	app.test("--expect", "表示 home", "--tap", "300,20", "--expect", "表示 set");

	app.write(`/** 選択欄と重ねる部品を操作する。 */
import { Button, Dialog, Drawer, Modal, Select, Sheet, Text, View, state } from "velix";

const color = state("red");
const open = state("");

/** 一度に一つだけ重ねて表示する。 */
export default function App() {
	const close = () => (open.value = "");

	return (
		<View>
			<Select aria-label="色" value={color.value}
				options={[{ value: "red", label: "赤" }, { value: "blue", label: "青" }]}
				onChange={(next) => (color.value = next)} />
			<Text>{\`色 \${color.value}\`}</Text>
			<Button onPress={() => (open.value = "dialog")}>確認を開く</Button>
			<Button onPress={() => (open.value = "modal")}>全面を開く</Button>
			<Button onPress={() => (open.value = "sheet")}>下を開く</Button>
			<Button onPress={() => (open.value = "drawer")}>横を開く</Button>
			<Dialog visible={open.value === "dialog"} onClose={close}>
				<Text>確認</Text>
				<Button onPress={close}>閉じる</Button>
			</Dialog>
			<Modal visible={open.value === "modal"} onClose={close}><Text>全面</Text></Modal>
			<Sheet visible={open.value === "sheet"} onClose={close}><Text>下</Text></Sheet>
			<Drawer visible={open.value === "drawer"} onClose={close}><Text>横</Text></Drawer>
		</View>
	);
}
`);
	app.test("--press", "色", "--press", "青", "--expect", "色 blue");
	app.test("--press", "確認を開く", "--expect", "確認", "--press", "閉じる");
	app.test("--press", "全面を開く", "--expect", "全面");
	app.test("--press", "下を開く", "--expect", "下");
	app.test("--press", "横を開く", "--expect", "横");
	assert(app.modules().includes("velix/overlay"));
	assert(app.modules().includes("velix/picker"));

	app.write(`/** 表示だけの部品と入力欄をまとめて描く。 */
import {
	Canvas, Column, Container, DatePicker, Divider, Row, SafeAreaView, ScrollView,
	Spacer, Stack, Text, TextArea, TimePicker, View,
} from "velix";

/** 型と変換を通り、文字が画面に出ることを確かめる。 */
export default function App() {
	return (
		<SafeAreaView>
			<Container>
				<Row><Text>左</Text><Spacer /><Text>右</Text></Row>
				<Divider />
				<Column><Stack><View /></Stack></Column>
				<ScrollView style={{ height: 40 }}><Text>長い内容</Text></ScrollView>
				<TextArea value="" rows={2} placeholder="メモ" />
				<DatePicker value="2026-01-31" />
				<TimePicker value="09:00" minuteStep={5} />
				<Canvas aria-label="図" style={{ width: 40, height: 40 }}
					commands={[{ type: "rect", x: 0, y: 0, width: 40, height: 40, fill: "#2563eb" }]} />
			</Container>
		</SafeAreaView>
	);
}
`);
	app.check();
	app.test("--expect", "左", "--expect", "右", "--expect", "長い内容");

	// ガイドの一式で完結する例は、書いたまま検査できることを確かめる。
	app.write(snippet("docs/use/fold.md"));
	app.check();
});
console.log("UI 部品の検証が通りました");
