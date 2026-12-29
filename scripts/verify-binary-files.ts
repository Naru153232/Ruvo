/** バイト列のファイルをメモリの代役で確かめる。Node に --expose-gc を付けると保持量も調べる。 */
import assert from "node:assert/strict";
import { setImmediate as turn } from "node:timers/promises";
import { createMemoryFileSystem } from "../packages/ruvo/src/data/files.ts";

const files = createMemoryFileSystem();
const data = Uint8Array.from({ length: 1000 }, (_, index) => index % 256);

assert.equal(await files.readBytes("写真.bin"), null);
await files.writeBytes("写真.bin", data);
assert.deepEqual(await files.readBytes("写真.bin"), data);
await assert.rejects(files.writeBytes("写真.bin", data), { code: "exists" });
await files.writeBytes("写真.bin", new Uint8Array(0), { overwrite: true });
assert.deepEqual(await files.readBytes("写真.bin"), new Uint8Array(0));
await assert.rejects(files.readText("写真.bin").then(() => files.writeBytes("大.bin",
	new Uint8Array(4 * 1024 * 1024 + 1))), { code: "too_large" });

// テキストとして書いた内容は、UTF-8 のバイト列として読める。
await files.writeText("メモ.txt", "雨🌧");
assert.deepEqual(await files.readBytes("メモ.txt"), new TextEncoder().encode("雨🌧"));
assert.equal(await files.readText("メモ.txt"), "雨🌧");

// 不正な UTF-8 は置換せず、失敗にする。
await files.writeBytes("壊.bin", Uint8Array.of(0xff));
await assert.rejects(files.readText("壊.bin"), { code: "corrupt" });

/** 非同期処理と配列の領域の回収を待ち、同じ条件で読み取る。 */
async function sample(collect: () => void): Promise<NodeJS.MemoryUsage> {
	for (let i = 0; i < 3; i++) {
		await turn();
		collect();
	}

	return process.memoryUsage();
}

if (globalThis.gc) {
	const source = new Uint8Array(4 * 1024 * 1024);
	const before = await sample(globalThis.gc);
	const task = files.writeBytes("中止.bin", source);
	const sync = process.memoryUsage();

	task.cancel();
	await assert.rejects(task, { code: "cancelled" });
	assert.equal(await files.readBytes("中止.bin"), null);
	const held = await sample(globalThis.gc);

	// タスクと元の配列を保持しておく。入力一件分以上が余分に残っていたら失敗とする。
	task.cancel();
	assert.ok(sync.heapUsed - before.heapUsed < source.length, "中止できる前に文字列を作っている");
	assert.ok(held.heapUsed - before.heapUsed < source.length, "中止後も文字列が残っている");
	assert.ok(held.arrayBuffers - before.arrayBuffers < source.length, "中止後も複製が残っている");
}
