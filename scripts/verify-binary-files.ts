/** バイト列のファイルを、メモリの代役で読み書きして確かめる。 */
import assert from "node:assert/strict";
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
