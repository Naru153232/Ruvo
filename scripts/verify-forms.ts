/**
 * createForm の検証エラー、送信、送信の失敗、元に戻す操作を確かめる。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/forms.md"));
	app.check();

	app.write(`/** 入力の代わりにボタンで値を変えるフォーム。 */
import { Button, Text, View, createForm } from "velix";

/** 状態を一行の文字にして表示する。 */
export default function App() {
	const form = createForm({
		initial: { name: "" },
		validate: (values) => ({ name: values.name ? undefined : "名前が必要です" }),
		onSubmit: (values) => {
			if (values.name === "失敗") {
				throw new Error("送れません");
			}
		},
	});

	return (
		<View>
			<Text>{form.errors.name ?? "エラーなし"}</Text>
			<Text>{form.dirty ? "変更あり" : "変更なし"}</Text>
			<Text>{form.submitError ? "送信失敗" : "失敗なし"}</Text>
			<Button onPress={() => form.set("name", "Sora")}>入力する</Button>
			<Button onPress={() => form.set("name", "失敗")}>失敗する値</Button>
			<Button onPress={() => void form.submit()}>送信</Button>
			<Button onPress={() => form.reset()}>戻す</Button>
		</View>
	);
}
`);
	app.test("--expect", "変更なし", "--press", "送信", "--expect", "名前が必要です");
	app.test("--press", "送信", "--press", "入力する", "--expect", "エラーなし",
		"--expect", "変更あり");
	app.test("--press", "失敗する値", "--press", "送信", "--expect", "送信失敗");
	app.test("--press", "失敗する値", "--press", "送信", "--press", "戻す",
		"--expect", "変更なし", "--expect", "失敗なし");
});
console.log("フォームの検証が通りました");
