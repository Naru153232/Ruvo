/**
 * ファイル選択の SDK を代役で検証する。OS の画面は開かない。
 * 実行例: node --experimental-strip-types scripts/verify-file-picker.ts
 */
import assert from "node:assert/strict";
import { createFilePickerMock } from "../packages/ruvo/src/data/file-picker-mock.ts";

const saved: string[] = [];
const picker = createFilePickerMock(
	(kind) => kind === "image" ? { name: "写真.png", data: Uint8Array.of(1, 2, 3) } : null,
	({ name, data }) => { saved.push(`${name}:${data.join(",")}`); },
);
const file = await picker.pick({ kind: "image" });

await picker.save(file.name, file.data);
assert.deepEqual(saved, ["写真.png:1,2,3"]);
await assert.rejects(picker.pick(), { code: "cancelled" });
await assert.rejects(picker.save("../外", file.data), { code: "invalid" });
await assert.rejects(picker.save("大.bin", new Uint8Array(4 * 1024 * 1024 + 1)),
	{ code: "too_large" });
console.log("ファイル選択の SDK を検証しました");
