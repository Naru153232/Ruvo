/**
 * 通信、機密情報の保存、共有、本人確認を、ガイドに掲載した代役の例で確かめる。
 * 画面を開かない環境で使えない OS の機能は、例が失敗せず表示できることを調べる。
 * 実際の通信、端末の保存先、共有先は使わない。
 */
import assert from "node:assert/strict";
import { snippet, withApp } from "./lib/app-test.ts";

/** ガイドの名前、操作、操作後の表示、代役のモジュール。 */
const guides: [string, string, string, string][] = [
	["network", "あいさつを読む", "こんにちは", "velix/network-mock"],
	["secure-storage", "保存する", "保存しました", "velix/secret-mock"],
	["share", "共有する", "渡した文字: 桜が咲いていました", "velix/share-mock"],
	["biometrics", "メモを開く", "買い物: りんご", "velix/biometric-mock"],
];

withApp((app) => {
	for (const [name, button, expected, mock] of guides) {
		app.write(snippet("docs/use/" + name + ".md"));
		app.test("--press", button, "--expect", expected);
		assert(app.modules().includes(mock), mock);
	}

	app.write(snippet("docs/use/widgets.md"));
	app.test("--press", "飲んだ", "--expect", "1 杯");

	app.write(snippet("docs/use/menu-bar.md"));
	app.test("--expect", "0");
});
console.log("端末のサービスの検証が通りました");
