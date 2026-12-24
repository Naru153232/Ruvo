/**
 * Web で、指の長押しによる文字の選択と、つまみとメニューを検証する。
 *
 * 使い方: 文字を表示するアプリを `velix dev web` で開き、
 * `node scripts/verify-web-selection.ts <URL>` を実行する。
 */
import assert from "node:assert/strict";
import { setTimeout as sleep } from "node:timers/promises";

import { localUrl, withPage } from "./web/browser.ts";

/** 長押しとみなされるまで、余裕を持って待つ時間。 */
const LONG_PRESS = 900;
const SHOWN = "!document.querySelector('#velix-selection').hidden";
const MENU_SHOWN = `${SHOWN} && !document.querySelector('.velix-selection-menu').hidden`;

/** つまみの左上の位置を読む式を作る。 */
function handleAt(index: number): string {
	return `(() => {
		const handle = document.querySelectorAll(".velix-selection-handle")[${index}];
		const { x, y, width } = handle.getBoundingClientRect();
		return { x: x + width / 2, y: y + 8 };
	})()`;
}

await withPage(localUrl(), async (page) => {
	// 読み上げ用の要素は、画面の文字と同じ位置にある。
	const text = await page.evaluate(`(() => {
		const items = [...document.querySelectorAll("#velix-accessibility > span:not([role])")];
		const item = items.find((element) => element.textContent.trim().length > 3);
		if (!item) return null;
		const { x, y, height } = item.getBoundingClientRect();
		return { x: x + 12, y: y + height / 2 };
	})()`) as { x: number; y: number } | null;

	assert(text, "4文字以上の Text を表示するアプリを開いてください");
	assert.equal(await page.evaluate(SHOWN), false, "選ぶ前につまみが出ています");

	await page.touch("touchStart", text.x, text.y);
	await sleep(LONG_PRESS);
	await page.waitFor(SHOWN);
	assert.equal(await page.evaluate(MENU_SHOWN), false, "触れている間はメニューを出しません");
	await page.touch("touchEnd");
	await page.waitFor(MENU_SHOWN);

	const start = await page.evaluate(handleAt(0)) as { x: number; y: number };
	const end = await page.evaluate(handleAt(1)) as { x: number; y: number };

	// 末尾のつまみを左へ動かし、先頭を追い越しても選択が続くことを確かめる。
	await page.touch("touchStart", end.x, end.y);
	await page.touch("touchMove", start.x + 1, end.y);
	await page.touch("touchMove", Math.max(start.x - 20, 1), end.y);
	assert.equal(await page.evaluate(MENU_SHOWN), false, "動かしている間はメニューを隠します");
	await page.touch("touchEnd");
	await page.waitFor(SHOWN);

	// 実際のクリップボードには触れず、渡される文字だけを確かめる。
	const copied = await page.evaluate(`(() => {
		let text = "";
		navigator.clipboard.writeText = async (value) => { text = value; };
		const [copy, selectAll] = document.querySelectorAll(".velix-selection-menu > button");
		selectAll.click();
		copy.click();
		return text;
	})()`);

	assert(typeof copied === "string" && copied.trim().length > 3, "選んだ文字をコピーできません");
	assert.equal(await page.evaluate(MENU_SHOWN), false, "コピーの後はメニューを隠します");
});
console.log("Web の指での文字の選択を検証しました");
