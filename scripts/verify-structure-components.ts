/**
 * 画面の構造の部品のガイドの例が型検査を通り、画面を開かずに操作できることを確かめる。
 * 使い方: node --experimental-strip-types scripts/verify-structure-components.ts [ruvo の実行ファイル]
 */
import assert from "node:assert/strict";
import { snippet, withApp } from "./lib/app-test.ts";

/** ガイドと、その例で順に行う操作。 */
const guides: Record<string, string[]> = {
	// グラフの文字は描画と読み上げの説明にまとまるので、エラーなく表示できることだけを確かめる。
	"chart": [],
	"data-table": ["--press", "名前", "--press", "名前 りんご, 値段 180", "--expect", "名前 みかん, 値段 90"],
	"form-section": ["--expect", "版", "--expect", "この端末に保存します。"],
	"label": ["--expect", "利用規約", "--expect", "お気に入り"],
	"reorderable-list": ["--expect", "散歩", "--expect", "買い物"],
	"split-view": ["--press", "受信箱", "--press", "手紙を開く", "--expect", "本文"],
	"toolbar": ["--press", "追加", "--expect", "メモはありません"],
	"tree-view": ["--press", "App.tsx", "--press", "src", "--expect", "src"],
	"view-that-fits": ["--press", "新しいメモを作る", "--expect", "写真を読み込む"],
};

/** 行を選ぶ操作と、`render` の列の中のボタンが、どちらも支援技術から押せることを確かめる。 */
const table = `
import { Button, DataTable, Text, View, state } from "ruvo";

const picked = state("なし");
const edited = state("なし");

export default function App() {
	return (
		<View>
			<DataTable
				columns={[
					{ key: "name", title: "名前" },
					{
						key: "edit",
						title: "操作",
						render: (row: { name: string }) => (
							<Button title={row.name + "を編集"} onPress={() => (edited.value = row.name)} />
						),
					},
				]}
				data={[{ name: "りんご" }]}
				keyExtractor={(row) => row.name}
				onSelectionChange={(next) => (picked.value = String(next[0]))}
			/>
			<Text>選択: {picked.value}</Text>
			<Text>編集: {edited.value}</Text>
		</View>
	);
}
`;

/** 入らない候補は、作ったままでも押せないことと、選んだ候補が押せることを確かめる。 */
const fits = `
import { Button, Text, View, ViewThatFits, state } from "ruvo";

const pressed = state("なし");

export default function App() {
	return (
		<View>
			<View style={{ width: 160 }}>
				<ViewThatFits>
					<View style={{ width: 400 }}>
						<Button title="広い候補" onPress={() => (pressed.value = "広い")} />
					</View>
					<Button title="狭い候補" onPress={() => (pressed.value = "狭い")} />
				</ViewThatFits>
			</View>
			<Text>押した: {pressed.value}</Text>
		</View>
	);
}
`;

withApp((app) => {
	for (const [name, actions] of Object.entries(guides)) {
		app.write(snippet(`docs/use/${name}.md`));
		app.check();
		app.test(...actions);
	}

	app.write(table);
	app.check();
	app.test("--press", "名前 りんご", "--expect", "選択: りんご");
	app.test("--press", "りんごを編集", "--expect", "編集: りんご");

	app.write(fits);
	app.check();
	app.test("--press", "狭い候補", "--expect", "押した: 狭い");
	assert.throws(() => app.test("--press", "広い候補"), "隠れた候補は押せません");
});
console.log("構造の部品の検証が通りました");
