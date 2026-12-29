// effect の同期的な再代入でも書き込んだ順に保存し、最後の値を復元する。
import assert from "node:assert/strict";
import { test } from "node:test";
import { setImmediate as turn } from "node:timers/promises";
import { installMockHost } from "./mock-host.ts";

installMockHost();
const { persisted } = await import("ruvo/persisted");
const { createMemoryStorage } = await import("ruvo/storage");
const { effect } = await import("ruvo/state");

test("値の通知で 101 を 100 に丸めても最後の保存と表示が一致する", async () => {
	const storage = createMemoryStorage();
	const writes: string[] = [];
	const progress = persisted("progress", 0, {
		...storage,
		/** 実際に保存された順も確認する。 */
		set(key, value) {
			writes.push(value);
			return storage.set(key, value);
		},
	});

	await turn();
	assert.equal(progress.ready, true);
	const stop = effect(() => {
		if (progress.value > 100) {
			progress.value = 100;
		}
	});

	progress.value = 101;
	await turn();
	stop();
	assert.equal(progress.error, undefined);
	assert.equal(progress.value, 100);
	assert.deepEqual(writes, ["101", "100"]);
	assert.equal(await storage.get("progress"), "100");
});

test("読み込みより先に代入した場合も自動補正の結果を残す", async () => {
	const storage = createMemoryStorage();

	await storage.set("progress", "42");
	const progress = persisted("progress", 0, storage);
	const stop = effect(() => {
		if (progress.value < 0) {
			progress.value = 0;
		}
	});

	progress.value = -1;
	await turn();
	stop();
	assert.equal(progress.ready, true);
	assert.equal(progress.value, 0);
	assert.equal(await storage.get("progress"), "0");
});
