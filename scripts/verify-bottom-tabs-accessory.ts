/**
 * 下タブのバーの上の欄が、SwiftUI の `tabViewBottomAccessory` と同じ指定で使えることを確かめる。
 */
import { withApp } from "./lib/app-test.ts";

const source = `import { BottomTab, Text } from "ruvo";

export default function App() {
	return (
		<BottomTab.View
			options={{
				appearance: "glass",
				minimizeBehavior: "onScrollUp",
				accessory: ({ placement }) => <Text>{placement === "expanded" ? "広い欄" : "行の中"}</Text>,
			}}
		>
			<BottomTab.Item title="ホーム">
				<Text>ホームの内容</Text>
			</BottomTab.Item>
		</BottomTab.View>
	);
}
`;

withApp((app) => {
	app.write(source);
	app.check();
	app.test("--expect", "広い欄", "--expect", "ホームの内容");
});
console.log("BottomTab のバーの上の欄の検証が通りました");
