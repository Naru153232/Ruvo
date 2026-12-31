/**
 * 通信、機密情報の保存、共有、本人確認を、ガイドに掲載した代役の例で確かめる。
 * 画面を開かない環境で使えない OS の機能は、例が失敗せず表示できることを調べる。
 * 実際の通信、端末の保存先、共有先は使わない。
 */
import assert from "node:assert/strict";
import { guideFiles, snippet, withApp } from "./lib/app-test.ts";

/** ガイドの名前、操作、操作後の表示、代役のモジュール。 */
const guides: [string, string, string, string][] = [
	["network", "あいさつを読む", "こんにちは", "ruvo/network-mock"],
	["secure-storage", "保存する", "保存しました", "ruvo/secret-mock"],
	["share", "共有する", "渡した文字: 桜が咲いていました", "ruvo/share-mock"],
	["biometrics", "メモを開く", "買い物: りんご", "ruvo/biometric-mock"],
];

withApp((app) => {
	for (const [name, button, expected, mock] of guides) {
		app.write(snippet("docs/use/" + name + ".md"));
		app.test("--press", button, "--expect", expected);
		assert(app.modules().includes(mock), mock);
	}

	app.write(snippet("docs/use/menu-bar.md"));
	app.test("--expect", "0");
});

// ウィジェットの例は起動用の index.ts も差し替えるので、専用のアプリで検証する。
withApp((app) => {
	const files = guideFiles("docs/use/widgets.md");

	for (const name of ["cups.ts", "App.tsx", "HomeWidgets.tsx", "index.ts"]) {
		assert(files.has(name), name);
	}

	for (const [name, source] of files) {
		app.writeFile(name, source);
	}

	app.test("--expect", "0 杯", "--press", "飲んだ", "--expect", "1 杯");
	assert(app.modules().includes("ruvo/widgets"));
});
console.log("端末のサービスの検証が通りました");
