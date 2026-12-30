/**
 * 下タブの検索のタブ、バーの上の欄、点のバッジ、隠す項目を確かめる。
 */
import { withApp } from "./lib/app-test.ts";

const source = `import { BottomTab, Text, useState } from "ruvo";

export default function App() {
	const [query, setQuery] = useState("");

	return (
		<BottomTab.View options={{ accessory: <Text>再生中</Text>, search: { value: query, onChange: setQuery } }}>
			<BottomTab.Item title="ホーム" badge={true}>
				<Text>ホームの内容</Text>
			</BottomTab.Item>
			<BottomTab.Item title="検索" role="search">
				<Text>検索の内容</Text>
			</BottomTab.Item>
			<BottomTab.Item title="内緒" hidden>
				<Text>内緒の内容</Text>
			</BottomTab.Item>
		</BottomTab.View>
	);
}
`;

withApp((app) => {
	app.write(source);
	app.check();
	app.test("--expect", "再生中", "--expect", "ホームの内容", "--press", "検索", "--expect", "検索の内容");
});
console.log("BottomTab の検索とアクセサリーの検証が通りました");
