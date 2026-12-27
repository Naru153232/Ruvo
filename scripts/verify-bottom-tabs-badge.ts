/**
 * OS のタブバーのない環境で、アイコンとバッジのある BottomTab が作れることを確かめる。
 */
import { withApp } from "./lib/app-test.ts";

const source = `import { BottomTab, Text } from "ruvo";

export default function App() {
	return (
		<BottomTab.View>
			<BottomTab.Item title="通知" icon={<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8" /></svg>} badge={3}>
				<Text>内容</Text>
			</BottomTab.Item>
		</BottomTab.View>
	);
}
`;

withApp((app) => {
	app.write(source);
	app.check();
	app.test("--expect", "通知", "--expect", "3", "--expect", "内容");
});
console.log("BottomTab のアイコンとバッジの検証が通りました");
