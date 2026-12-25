/**
 * NativeBottomTabs が、OS のタブバーのない環境で BottomTabs になることを確かめる。
 */
import { withApp } from "./lib/app-test.ts";

const source = `import { Text } from "ruvo";
import { NativeBottomTabs } from "ruvo/native-tabs";

export default function App() {
	return (
		<NativeBottomTabs items={[{ value: "a", label: "ホーム" }]} value="a">
			<Text>内容</Text>
		</NativeBottomTabs>
	);
}
`;

withApp((app) => {
	app.write(source);
	app.check();
	app.test("--expect", "ホーム", "--expect", "内容");
});
console.log("NativeBottomTabs の検証が通りました");
