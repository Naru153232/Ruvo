/**
 * lazy() の部品が Suspense の後に表示されることを確かめる。
 */
import { withApp } from "./lib/app-test.ts";

const source = `import { Button, Suspense, Text, View, lazy, useState } from "velix";

const Panel = lazy(() => Promise.resolve({ default: () => <Text>読み込みました</Text> }));

export default function App() {
	const [open, setOpen] = useState(false);

	return (
		<View>
			<Button onPress={() => setOpen(true)}>開く</Button>
			{open && (
				<Suspense fallback={<Text>読み込み中</Text>}>
					<Panel />
				</Suspense>
			)}
		</View>
	);
}
`;

withApp((app) => {
	app.write(source);
	app.check();
	app.test("--press", "開く", "--expect", "読み込みました");
});
console.log("lazy の検証が通りました");
