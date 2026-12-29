// バイト列の複製、Base64 のまとまりと中止処理を、実際の端末に書き込まずに確かめる。
import assert from "node:assert/strict";
import { test } from "node:test";
import { installMockHost } from "./mock-host.ts";

installMockHost();
const { createMemoryFileSystem } = await import("ruvo/files");
const { encodeBase64, decodeBase64, MAX_BYTES } = await import("ruvo/file-data");

test("書き込み前の変更が元の配列や Buffer の部分列から伝わらない", async () => {
	const files = createMemoryFileSystem();

	for (const input of [Uint8Array.of(0, 1, 2, 3), Buffer.from([0, 1, 2, 3])]) {
		const saving = files.writeBytes("photo", input.subarray(1, 3), { overwrite: true });

		input.fill(9);
		await saving;
		assert.deepEqual(await files.readBytes("photo"), Uint8Array.of(1, 2));
	}
});

test("最大サイズの書き込みも同じ呼び出し内で中止できる", async () => {
	const files = createMemoryFileSystem();
	const saving = files.writeBytes("photo", new Uint8Array(MAX_BYTES));

	saving.cancel();
	await assert.rejects(saving, { code: "cancelled" });
	assert.equal(await files.readBytes("photo"), null);
	await assert.rejects(files.writeBytes("photo", new Uint8Array(MAX_BYTES + 1)),
		{ code: "too_large" });
});

test("Base64 の端数と 4096 文字の区切りをまたぐ内容が一致する", () => {
	for (const size of [0, 1, 2, 3, 4, 3070, 3071, 3072, 3073, 6144, 6145, 6146]) {
		const input = Buffer.from(Uint8Array.from({ length: size }, (_, i) => (i * 137) & 255));
		const text = encodeBase64(input);

		assert.equal(text, input.toString("base64"));
		assert.deepEqual(Buffer.from(decodeBase64(text)), input);
	}

	for (const invalid of ["=", "AA=", "A===", "AA=A", "=?==", "ABあD", "AAAA\n==="]) {
		assert.throws(() => decodeBase64(invalid), { code: "corrupt" });
	}
});
