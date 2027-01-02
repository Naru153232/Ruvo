/** ドロップダウンとツールバーの標準メニュー、ガラスボタンの表示範囲を比べる。 */
import { Button, ContextMenu, GlassView, MenuButton, SystemButton, Text, Toolbar, View, useState } from "ruvo";
import type { JSXElement } from "ruvo";

/** ボタンが見切れる場所も作り、ほかのボタンの影だけが枠の外に出ることを確かめる。 */
export default function App(): JSXElement {
	const [result, setResult] = useState("待機中");
	const actions = [
		{ label: "保存する", onPress: () => setResult("保存した") },
		{ label: "選択中", checked: true, onPress: () => setResult("選択した") },
		{ label: "削除する", destructive: true, disabled: true, onPress: () => setResult("誤操作") },
	];
	const trailing = (
		<MenuButton variant="bordered" items={actions} title="項目"
			onOpen={() => setResult("標準を開いた")} onClose={() => setResult("標準を閉じた")}>
			操作
		</MenuButton>
	);

	return (
		<Toolbar title="メモ" trailing={trailing} style={{ padding: "80px 16px" }}>
			<View style={{ gap: 12, padding: 12 }}>
				<SystemButton title="消す" variant="bordered" destructive
					onPress={() => setResult("消した")} />
				<SystemButton title="確定" variant="prominent" onPress={() => setResult("確定した")} />
				<SystemButton title="戻る" onPress={() => setResult("戻った")} />
				<View style={{ height: 18, overflow: "hidden" }}>
					<SystemButton title="一部" variant="bordered" />
				</View>
				<Text>{result}</Text>
				<ContextMenu mode="dropdown" items={[
					{ label: "並べ替える", onPress: () => setResult("並べ替えた") },
				]}>
					<Button>開く</Button>
				</ContextMenu>
				<ContextMenu mode="dropdown" native role="button" aria-label="時間割を選択"
					items={[
						{ label: "今週", checked: true, onPress: () => setResult("今週") },
						{ label: "時間割を追加", separatorBefore: true, onPress: () => setResult("追加した"),
							icon: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M11 3h2v8h8v2h-8v8h-2v-8H3v-2h8z"/></svg>' },
					]}>
					<GlassView interactive style={{ height: 48, borderRadius: 24, justifyContent: "center" }}>
						<Text>時間割を選択</Text>
					</GlassView>
				</ContextMenu>
			</View>
		</Toolbar>
	);
}
