/**
 * クリップボードの代役を検証する。端末の内容は読み書きしない。
 * 実行例: node --experimental-strip-types scripts/verify-clipboard.ts
 */
import assert from "node:assert/strict";
import { createClipboardMock } from "../packages/ruvo/src/data/clipboard-mock.ts";

const clipboard = createClipboardMock();
const png = Uint8Array.of(0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a);

assert.equal(await clipboard.readText(), null);
await clipboard.writeText("散歩");
assert.equal(await clipboard.readText(), "散歩");
await clipboard.writeImage(png);
assert.equal(await clipboard.readText(), null);
assert.deepEqual(await clipboard.readImage(), png);
console.log("クリップボードの代役を検証しました");
