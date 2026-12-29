// 画面とウィンドウで、設定を重ねたときの優先順、破棄、再登録を同じ順序で確かめる。
import assert from "node:assert/strict";
import { test } from "node:test";
import type { Engine } from "ruvo/runtime";
import { installMockHost } from "./mock-host.ts";

installMockHost();
await import("ruvo/operation");
const engine = (globalThis as typeof globalThis & { __ruvo: Engine }).__ruvo;
const cleanups: Array<() => void> = [];
const sent: unknown[][] = [];

engine.onDispose = (cleanup) => { cleanups.push(cleanup); };
engine.commit = (ops) => { sent.push(...ops); };
const { Screen } = await import("ruvo/screen");
const clearScreen = cleanups.pop()!;
const { Window } = await import("ruvo/window");
const clearWindow = cleanups.pop()!;

for (const item of [
	{
		name: "screen",
		first: () => Screen.apply({ keepAwake: true, statusBarContent: "light" }),
		second: () => Screen.apply({ statusBarContent: "dark" }),
		invalid: () => Screen.apply({ statusBarContent: "bad" as never }),
		clear: clearScreen,
		defaults: {
			statusBarHidden: false, statusBarContent: "auto", orientation: "auto", keepAwake: false,
		},
		combined: { keepAwake: true, statusBarContent: "dark" },
	},
	{
		name: "window",
		first: () => Window.apply({ title: "資料", fullscreen: true }),
		second: () => Window.apply({ title: "編集" }),
		invalid: () => Window.apply({ width: 32 }),
		clear: clearWindow,
		defaults: { title: null, width: null, height: null, fullscreen: false },
		combined: { title: "編集", fullscreen: true },
	},
]) {
	test(`${item.name} は解除、破棄、再登録で今有効な項目だけを送る`, () => {
		sent.length = 0;
		const first = item.first();
		const second = item.second();
		const copy = item.second();

		assert.equal(sent.length, 2);
		assert.deepEqual(sent[1], [item.name, 0, { ...item.defaults, ...item.combined }]);
		assert.throws(item.invalid, { code: "invalid" });
		second();
		second();
		assert.equal(sent.length, 2);
		copy();
		assert.deepEqual(sent[2], sent[0]);
		item.clear();
		assert.deepEqual(sent[3], [item.name, 0, item.defaults]);

		const current = item.first();

		first();
		assert.equal(sent.length, 5);
		assert.deepEqual(sent[4], sent[0]);
		current();
		current();
		assert.equal(sent.length, 6);
		assert.deepEqual(sent[5], sent[3]);
	});
}
