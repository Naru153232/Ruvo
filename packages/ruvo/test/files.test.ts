// 手元のファイルに触れずに名前の規則、内容の制限、中止、ホストからの応答を確かめる。
import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";
import type { Engine } from "ruvo/runtime";
import type { WriteOptions } from "ruvo/files";

installMockHost();
const engine = (globalThis as unknown as { __ruvo: Engine }).__ruvo;
const { FileSystem, createMemoryFileSystem, DeviceError } = await import("ruvo/device");

test("明示したテスト用の領域だけを使い、実際の保存先と取り違えない", async () => {
	engine.hostInfo = { name: "headless", storage: true };
	assert.equal(FileSystem.isAvailable(), false);
	await assert.rejects(FileSystem.list(), { code: "unavailable" });
	const first = createMemoryFileSystem();
	const second = createMemoryFileSystem();

	assert.ok(first.isAvailable());
	assert.deepEqual(await first.list(), []);
	const keys = ["便り🌸.txt", "が", "か\u3099", "__proto__", "A", "a", "\ue000", "🌊"];

	for (const key of keys) {
		assert.equal(await first.readText(key), null);
		await first.writeText(key, "");
		assert.equal(await first.readText(key), "");
		assert.equal(await second.readText(key), null);
	}

	const names = await first.list();

	assert.deepEqual(names, keys.sort());
	names.pop();
	assert.equal((await first.list()).length, keys.length);
	await first.remove("A");
	await first.remove("A");
	assert.equal(await first.readText("A"), null);
	assert.equal(await first.readText("a"), "");
});

test("上書きは呼び出した時点で許可された場合だけ行う", async () => {
	const disk = createMemoryFileSystem();

	await disk.writeText("a", "初版");

	for (const invalid of [1, [], "true", null, { overwrite: 1 }]) {
		await assert.rejects(disk.writeText("a", "変更", invalid as WriteOptions), { code: "invalid" });
	}

	for (const option of [{}, { overwrite: false }, Object.create({ overwrite: true })]) {
		const action = disk.writeText("a", "変更", option);

		option.overwrite = true;
		await assert.rejects(action, { code: "exists" });
	}

	const save = disk.writeText("a", "変更", { overwrite: true });

	save.cancel();
	await assert.rejects(save, { code: "cancelled" });
	assert.equal(await disk.readText("a"), "初版");
	await disk.writeText("a", "変更", { overwrite: true });
	assert.equal(await disk.readText("a"), "変更");
});

test("単一の名前だけを受け付け、UTF-8 のサイズと件数を制限する", async () => {
	const disk = createMemoryFileSystem();

	for (const name of ["", ".", "..", "a/b", "a\\b", ".v", "x:", "a\u0085", " b", "b\u3000",
		"\0", "a\tb", "\ud800", false, null]) {
		await assert.rejects(disk.writeText(name as string, ""), { code: "invalid" });
		await assert.rejects(disk.remove(name as string), { code: "invalid" });
	}

	for (const value of [null, 42, "\udfff"]) {
		await assert.rejects(disk.writeText("a", value as string), { code: "invalid" });
	}

	const max = "波".repeat(32);
	const text = "🌸".repeat(65536);

	await assert.rejects(disk.readText(max + "a"), { code: "too_large" });
	await assert.rejects(disk.writeText(max, text + "x"), { code: "too_large" });
	await disk.writeText(max, text);
	assert.equal(await disk.readText(max), text);

	for (let i = 1; i < 128; i++) {
		await disk.writeText(String(i), ".");
	}

	await assert.rejects(disk.writeText("extra", ""), { code: "too_large" });
	await disk.writeText(max, "", { overwrite: true });
	await disk.remove(max);
	await disk.writeText("extra", "");
});

test("ネイティブの要求の種類と、破損した一覧や失敗した応答を確認する", async (t) => {
	engine.hostInfo = { name: "ios", storage: false, files: true };
	assert.ok(FileSystem.isAvailable());
	const sent: unknown[][] = [];

	t.mock.method(engine, "commit", (ops: unknown[][]) => { sent.push(...ops); });
	/** ホストの受信処理の代わりに、一件の完了を伝える。 */
	async function reply(value: string | null, error?: string): Promise<void> {
		await Promise.resolve();
		engine.deviceResult!({ id: engine.deviceId!, value, error });
	}
	const listing = FileSystem.list();

	await reply('["b","A"]');
	assert.deepEqual(await listing, ["A", "b"]);
	assert.deepEqual(sent[0].slice(2), ["listFiles"]);

	for (const item of [null, "[", "false", '[".."]', '["x","x"]', "[12]"]) {
		const job = FileSystem.list();

		await reply(item);
		await assert.rejects(job, (e) => e instanceof DeviceError && e.code === "corrupt");
	}

	const write = FileSystem.writeText("a", "b");

	await reply(null, "exists");
	await assert.rejects(write, { code: "exists" });
	assert.deepEqual(sent.at(-1)?.slice(2), ["writeText", "a", "b"]);
	const replace = FileSystem.writeText("a", "c", { overwrite: true });

	await reply(null);
	await replace;
	assert.deepEqual(sent.at(-1)?.slice(2), ["overwriteText", "a", "c"]);
	const remove = FileSystem.remove("a");

	await Promise.resolve();
	assert.deepEqual(sent.at(-1)?.slice(2), ["removeFile", "a"]);
	remove.cancel();
	await assert.rejects(remove, { code: "cancelled" });
	assert.deepEqual(sent.at(-1), ["storage", engine.deviceId, "cancel"]);
});

test("バイナリとして保存しても、テキストの読み取りは UTF-8 で 256 KiB まで", async () => {
	const disk = createMemoryFileSystem();

	await disk.writeBytes("a", new Uint8Array(256 * 1024).fill(65));
	assert.equal((await disk.readText("a"))?.length, 256 * 1024);
	await disk.writeBytes("a", new Uint8Array(256 * 1024 + 1).fill(65), { overwrite: true });
	await assert.rejects(disk.readText("a"), { code: "corrupt" });
	assert.equal((await disk.readBytes("a"))?.length, 256 * 1024 + 1);
});
