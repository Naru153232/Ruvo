/**
 * Web の触覚、画面を消さない設定、向きの固定を、ブラウザの機能を差し替えて検証する。
 *
 * 使い方: `velix dev web` でアプリを開き、`node scripts/verify-web-device.ts <URL>` を実行する。
 * 実際の振動や画面の設定は変えない。
 */
import assert from "node:assert/strict";

import { localUrl, withPage } from "./web/browser.ts";

/** 差し替えた機能が受けた依頼を、順に記録して返す。 */
const CHECK = `(async () => {
	const calls = [];
	const define = (target, name, value) =>
		Object.defineProperty(target, name, { configurable: true, value });

	define(navigator, "vibrate", (duration) => { calls.push("vibrate " + duration); return true; });
	define(navigator, "wakeLock", {
		request: async (type) => {
			const lock = { released: false, release: async () => {
				lock.released = true;
				calls.push("release");
			} };
			calls.push("request " + type);
			return lock;
		},
	});
	define(screen.orientation, "lock", async (value) => { calls.push("lock " + value); });
	define(screen.orientation, "unlock", () => { calls.push("unlock"); });

	const { Device } = await import(new URL("device.js", location.href));
	const device = new Device();
	const settle = () => new Promise((resolve) => setTimeout(resolve, 0));
	const support = device.support();

	for (const style of [0, 1, 2]) {
		device.impact(style);
	}

	device.setScreen(2, true);
	await settle();
	// 同じ設定では、もう一度頼まない。
	device.setScreen(2, true);
	await settle();
	device.setScreen(0, false);
	await settle();
	return { calls, support };
})()`;

await withPage(localUrl(), async (page) => {
	const { calls, support } = await page.evaluate(CHECK) as { calls: string[]; support: number };

	assert.deepEqual(calls, [
		"vibrate 10", "vibrate 20", "vibrate 40",
		"request screen", "lock landscape",
		"release", "unlock",
	]);
	assert.equal(support & 4, 4, "画面を消さない設定に対応していると答えません");
	assert.equal(support & 2, 0, "通常のタブで、向きの固定に対応していると答えています");
});
console.log("Web の端末の機能を検証しました");
