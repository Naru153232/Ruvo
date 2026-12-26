/**
 * Markdown の部品の説明のコードが型検査を通り、書式、HTML、リンクが画面に出ることを確かめる。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/markdown.md"));
	app.check();
	app.test("--expect", "はじめ方", "--expect", "インストール", "--expect", "iOS");

	app.write(`import { Markdown, state, Text, View } from "ruvo";

export default function App() {
	const opened = state("none");

	return (
		<View>
			<Text>{opened.value}</Text>
			<Markdown onLinkPress={(href) => (opened.value = href)}>
				{"[next](/next)\\n\\n<details><summary>more</summary>\\n\\n**hidden**\\n\\n</details>\\n\\n<script>secret</script>"}
			</Markdown>
		</View>
	);
}
`);
	app.check();
	app.test("--expect", "none", "--tap", "8,32", "--expect", "/next", "--press", "▶ more", "--expect", "hidden");
});
console.log("Markdown の検証が通りました");
