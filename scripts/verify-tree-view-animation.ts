/**
 * `TreeView` の行の出る動きを付けたまま、表示と開閉ができることを確かめる。動きの見た目は画面で確かめる。
 * 使い方: node --experimental-strip-types scripts/verify-tree-view-animation.ts
 */
import assert from "node:assert/strict";
import { withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(`/** 枝を開くと中の項目が現れる。 */
import { TreeView, View } from "ruvo";

export default function App() {
	return (
		<View>
			<TreeView data={[{ id: "src", label: "src", children: [{ id: "app", label: "App.tsx" }] }]} />
		</View>
	);
}
`);
	app.test("--expect", "src");
	app.test("--press", "src", "--expect", "App.tsx");
	assert(app.modules().includes("ruvo/tree-view"));
});
