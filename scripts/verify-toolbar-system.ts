/**
 * OS の帯に渡せる中身を持つ `Toolbar` が、型検査を通り、OS の帯がない環境では同じ書き方で
 * Ruvo が描いて操作できることを確かめる。
 * 使い方: node --experimental-strip-types scripts/verify-toolbar-system.ts [ruvo の実行ファイル]
 */
import { withApp } from "./lib/app-test.ts";

// iOS の UINavigationBar と UIToolbar の見た目、メニュー、押下は、画面がないと調べられない。
const source = `import { Button, ControlGroup, MenuButton, SymbolView, SystemButton, Text, Toolbar, state } from "ruvo";

const pressed = state("なし");

export default function App() {
	return (
		<Toolbar
			title="メモ"
			leading={<SystemButton title="戻る" onPress={() => (pressed.value = "戻る")} />}
			trailing={
				<Button aria-label="追加" onPress={() => (pressed.value = "追加")}>
					<SymbolView name="plus" fallback={<Text>+</Text>} />
				</Button>
			}
			bottom={
				<>
					<ControlGroup aria-label="文字の操作">
						<Button title="コピー" onPress={() => (pressed.value = "コピー")} />
						<Button title="貼り付け" />
					</ControlGroup>
					<MenuButton items={[{ label: "削除", destructive: true, onPress: () => {} }]}>操作</MenuButton>
				</>
			}
		>
			<Text>押した: {pressed.value}</Text>
		</Toolbar>
	);
}
`;

withApp((app) => {
	app.write(source);
	app.check();
	app.test("--press", "戻る", "--expect", "押した: 戻る");
	app.test("--press", "追加", "--expect", "押した: 追加");
	app.test("--press", "コピー", "--expect", "押した: コピー");
});
console.log("Toolbar の OS の帯の指定の検証が通りました");
