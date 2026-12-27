/**
 * `values` を指定した Slider と、Select の一覧を、生成直後のプロジェクトで操作して確かめる。
 * 画面は開かず、大きさを CSS で固定したスライダーを座標で押す。
 */
import { withApp } from "./lib/app-test.ts";

/** 幅 200px、高さ 40px のスライダーを左上に置く。 */
const css = `.root { align-items: flex-start; gap: 0; padding: 0; }
.ruvo-slider { width: 200px; height: 40px; margin: 0; padding: 0; }
`;

withApp((app) => {
	app.write(`/** 数値でない候補をスライダーで選ぶ。 */
import { Select, Slider, Text, View, state } from "ruvo";

const sizes = ["S", "M", "L", "XL", "XXL"];
const size = state("M");

/** 選んだ値を文字でも表示する。 */
export default function App() {
	return (
		<View className="root">
			<Slider aria-label="サイズ" values={sizes} value={size.value}
				onChange={(next) => (size.value = next)} />
			<Text>{\`サイズ \${size.value}\`}</Text>
			<Select options={sizes.map((item) => ({ value: item, label: item }))}
				value={size.value} onChange={(next) => (size.value = next)} />
		</View>
	);
}
`, css);
	app.check();
	app.test("--tap", "199,20", "--expect", "サイズ XXL");
	app.test("--tap", "100,20", "--expect", "サイズ L");
	app.test("--press", "M", "--press", "XL", "--expect", "サイズ XL");
});
