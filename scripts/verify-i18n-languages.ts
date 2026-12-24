/**
 * createI18n の複数形、同じ言語の別の地域の選択、書く向きを確かめる。
 */
import { withApp } from "./lib/app-test.ts";

const source = `
import { Text, View, createI18n } from "velix";

const i18n = createI18n({
	messages: {
		"ru-RU": { items: { one: "{count} файл", few: "{count} файла", many: "{count} файлов", other: "{count} файла" } },
		ar: { hello: "مرحبا" },
	},
	fallback: "ar",
	locale: "ru",
});

export default function App() {
	return (
		<View>
			<Text>{i18n.t("items", { count: 5 })}</Text>
			<Text>{i18n.direction}</Text>
		</View>
	);
}
`;

withApp((app) => {
	app.write(source);
	app.check();
	app.test("--expect", "5 файлов", "--expect", "ltr");
});
console.log("多言語の検証が通りました");
