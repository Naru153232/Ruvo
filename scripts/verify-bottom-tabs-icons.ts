/**
 * 下タブのアイコンに、画像、SVG のファイル、`<svg>` の部品、状態から作る関数を使えることを確かめる。
 */
import { writeFileSync } from "node:fs";
import { join } from "node:path";

import { withApp } from "./lib/app-test.ts";

const source = `import { BottomTab, Text } from "ruvo";
import logo from "./logo.svg";

/** 選択の状態で塗りを変える丸。 */
function Dot(props: { filled: boolean }) {
	return <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8" fill={props.filled ? "currentColor" : "none"} /></svg>;
}

export default function App() {
	return (
		<BottomTab.View>
			<BottomTab.Item title="画像" icon={logo}>
				<Text>画像の内容</Text>
			</BottomTab.Item>
			<BottomTab.Item title="部品" icon={<Dot filled={false} />}>
				<Text>部品の内容</Text>
			</BottomTab.Item>
			<BottomTab.Item title="関数" icon={({ selected }) => <Dot filled={selected} />}>
				<Text>関数の内容</Text>
			</BottomTab.Item>
		</BottomTab.View>
	);
}
`;

withApp((app) => {
	app.write(source);
	writeFileSync(
		join(app.dir, "src", "logo.svg"),
		`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" fill="#dc2626"/></svg>`,
	);
	app.check();
	app.test("--expect", "画像", "--expect", "部品", "--expect", "関数", "--expect", "画像の内容");
});
console.log("BottomTab の画像と部品のアイコンの検証が通りました");
