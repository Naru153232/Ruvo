/**
 * 操作部品と新しい部品のガイドの例が型検査を通り、OS の部品がない環境でも操作できることを確かめる。
 * 使い方: node --experimental-strip-types scripts/verify-native-controls.ts [ruvo の実行ファイル]
 */
import { snippet, withApp } from "./lib/app-test.ts";

const guides = [
	"bottom-sheet", "color-picker", "combo-box", "date-time-picker", "display", "gauge", "pager", "popover",
	"rating", "segmented-control", "swipe-actions", "system-button", "wheel-picker",
];

withApp((app) => {
	for (const name of guides) {
		app.write(snippet(`docs/use/${name}.md`));
		app.check();
	}

	app.write(snippet("docs/use/bottom-sheet.md"));
	app.test("--press", "絞り込む", "--expect", "条件を選ぶ");
	app.write(snippet("docs/use/popover.md"));
	app.test("--press", "並べ替え", "--expect", "並べ替えの条件");
});
console.log("操作部品の検証が通りました");
