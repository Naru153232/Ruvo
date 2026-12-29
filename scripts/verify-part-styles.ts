/**
 * 部品の中の部分と擬似要素を、アプリの CSS と `styles` で変えられることを生成直後のプロジェクトで確かめる。
 * 色は画面の文字に出ないので、警告なしで検査を通ることと、押せる大きさが変わることを見る。
 */
import { withApp } from "./lib/app-test.ts";

const css = `.root { align-items: flex-start; gap: 0; padding: 0; }
input::placeholder { color: #94a3b8; }
input::selection { background-color: #fde68a; }
.root { scrollbar-color: #2563eb transparent; }
.ruvo-spinner { color: #16a34a; --ruvo-track-color: #e2e8f0; }
.ruvo-rating { color: #db2777; }
`;

withApp((app) => {
	app.write(`/** 部分の指定を持つ部品を並べる。 */
import { Markdown } from "ruvo/markdown";
import { Avatar, Rating, Skeleton, Spinner, Tab, View } from "ruvo";

/** 指定を付けた部品を表示する。 */
export default function App() {
	return (
		<View className="root">
			<input placeholder="名前" />
			<Spinner aria-label="読み込み中" />
			<Rating value={3} />
			<Avatar name="Ada" />
			<Skeleton lines={3} />
			<Tab.View styles={{ tab: { height: 40 } }}>
				<Tab.Item name="一覧"><View /></Tab.Item>
			</Tab.View>
			<Markdown source="# 見出し" styles={{ heading: { color: "#2563eb" } }} />
		</View>
	);
}
`, css);
	app.test("--expect", "一覧", "--expect", "見出し");
});
