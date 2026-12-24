/**
 * Web で、複数行の入力欄の Page Up と Page Down を検証する。
 *
 * 使い方: `TextArea` のあるアプリを `velix dev web` で開き、
 * `node scripts/verify-web-page-keys.ts <URL>` を実行する。欄の内容は書き換わる。
 */
import assert from "node:assert/strict";

import { localUrl, withPage } from "./web/browser.ts";

const LINES = 40;
const FIELD = "document.querySelector('#velix-accessibility textarea:not(:disabled)')";
const CARET = `${FIELD}.selectionEnd`;

await withPage(localUrl(), async (page) => {
	assert(await page.evaluate(`Boolean(${FIELD})`), "TextArea を表示するアプリを開いてください");
	await page.evaluate(`${FIELD}.focus()`);
	await page.waitFor(`${FIELD}.id === "velix-text-input"`);
	await page.evaluate(`(() => {
		const field = ${FIELD};
		field.value = Array.from({ length: ${LINES} }, (_, index) => "行" + index).join("\\n");
		field.setSelectionRange(0, 0);
		field.dispatchEvent(new InputEvent("input", { inputType: "insertText" }));
	})()`);
	await page.waitFor(`${CARET} === 0`);

	await page.press("PageDown", "PageDown", 34);
	await page.waitFor(`${CARET} > 0`);
	const first = Number(await page.evaluate(CARET));

	await page.press("PageDown", "PageDown", 34);
	await page.waitFor(`${CARET} > ${first}`);
	await page.press("PageUp", "PageUp", 33);
	await page.waitFor(`${CARET} === ${first}`);
	await page.press("PageUp", "PageUp", 33);
	await page.waitFor(`${CARET} === 0`);
});
console.log("Web の Page Up と Page Down を検証しました");
