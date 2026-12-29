// 保存先の取り合い、失敗後の復旧、既存ファイルの保護を確認する。
import assert from "node:assert/strict";
import { test } from "node:test";
import type { TextFileSystem } from "ruvo/files";
import { installMockHost } from "./mock-host.ts";

installMockHost();
const { openDatabase } = await import("ruvo/database");
const { createMemoryFileSystem } = await import("ruvo/files");

test("別の実行環境と同時に行を追加しても、片方の保存が消えない", async () => {
	const disk = createMemoryFileSystem();
	const a = openDatabase("app", disk).table<number>("items");
	const b = openDatabase("app", { ...disk }).table<number>("items");

	assert.notEqual(a, b);
	assert.equal(await a.count(), 0);
	assert.equal(await b.count(), 0);
	await Promise.all([a.put("a", 1), b.put("b", 2)]);
	assert.equal(await a.count(), 2);
	assert.equal(await b.get("a"), 1);
	await Promise.all([b.put("c", 3), a.delete("a")]);
	assert.equal(await a.get("c"), 3);
	assert.equal(await b.get("a"), null);
	await a.clear();
	assert.deepEqual(await b.find(), []);
});

test("条件付き保存のない従来の保存先でも同じ表への更新を順番に書き込む", async () => {
	const disk = createMemoryFileSystem();
	const file = "db-app.items.json";
	const writes: string[] = [];
	const files: TextFileSystem = {
		isAvailable: disk.isAvailable,
		list: disk.list,
		readText: disk.readText,
		readBytes: disk.readBytes,
		writeBytes: disk.writeBytes,
		remove: disk.remove,
		/** 以前の保存先が受け取っていた名前と上書き指定も確認する。 */
		writeText(name, text, options) {
			assert.equal(name, file);
			assert.deepEqual(options, { overwrite: true });
			writes.push(text);
			return disk.writeText(name, text, options);
		},
	};
	const a = openDatabase("app", files).table<number>("items");
	const b = openDatabase("app", files).table<number>("items");

	assert.equal("compareAndSwapText" in files, false);
	assert.equal(a, b);
	await Promise.all([a.put("a", 1), b.put("b", 2)]);
	assert.deepEqual(writes, ['[["a",1]]', '[["a",1],["b",2]]']);
	assert.equal(await b.get("a"), 1);

	// 前の操作の後で保存先が変わっていたら、その内容を読み直してから更新する。
	await disk.writeText(file, '[["c",3]]', { overwrite: true });
	await a.put("d", 4);
	assert.equal(await b.delete("c"), true);
	assert.deepEqual(await a.find(), [{ id: "d", value: 4 }]);
	await b.clear();
	assert.equal(await disk.readText(file), "[]");
});

test("条件付き保存でも本文が上限を超えた表は書き換えない", async () => {
	const disk = createMemoryFileSystem();
	const file = "db-app.items.json";
	const data = new Uint8Array(256 * 1024 + 1).fill(65);

	await disk.writeBytes(file, data);
	await assert.rejects(disk.compareAndSwapText(file, null, "[]"), { code: "corrupt" });
	assert.deepEqual(await disk.readBytes(file), data);
});

test("行や ID の欠損、重複があれば書き換えずに返し、修復後は同じ表を使える", async () => {
	const disk = createMemoryFileSystem();
	const key = "db-app.tasks.json";
	const table = openDatabase("app", disk).table<number>("tasks");

	for (const text of [
		'[["old"]]', '[["a",1,2]]', '[["",1]]', '[["a",1],["a",2]]',
		'[["old",{"n":1e9999}]]', '[["old",[-1e9999]]]', "{}",
	]) {
		await disk.writeText(key, text, { overwrite: true });
		await assert.rejects(table.put("new", 1), { code: "corrupt" });
		assert.equal(await disk.readText(key), text);
	}

	await disk.writeText(key, "[]", { overwrite: true });
	await table.put("recovered", 0);
	assert.equal(await table.get("recovered"), 0);
});

test("競合が続く場合は書き込みを失敗として通知し、次回の試行を妨げない", async () => {
	const disk = createMemoryFileSystem();
	const swap = disk.compareAndSwapText;
	let calls = 0;

	disk.compareAndSwapText = (name, expected, text) => {
		calls++;
		return swap(name, "異なる内容", text);
	};

	const table = openDatabase("app", disk).table<number>("items");

	await assert.rejects(table.put("a", 3), { code: "busy" });
	assert.ok(calls > 1 && calls < 100);
	assert.deepEqual(await disk.list(), []);
	disk.compareAndSwapText = swap;
	await table.put("a", 4);
	assert.equal(await table.get("a"), 4);
});
