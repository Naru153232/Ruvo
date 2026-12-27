/**
 * 共有の SDK を代役で検証する。OS の共有画面は開かない。
 * 実行例: node --experimental-strip-types scripts/verify-share.ts
 */
import assert from "node:assert/strict";
import { createShareMock } from "../packages/ruvo/src/data/share-mock.ts";

const received: string[] = [];
const share = createShareMock(({ text, url }) => { received.push(text, url); });

await share.open({ text: "桜が咲いていました", url: "https://example.com/" });
assert.deepEqual(received, ["桜が咲いていました", "https://example.com/"]);

// 空の内容と、https 以外のリンクは渡さない。
await assert.rejects(share.open({}), { code: "invalid" });
await assert.rejects(share.open({ url: "http://example.com/" }), { code: "invalid" });
assert.equal(received.length, 2);

const closed = createShareMock(() => "cancelled");

await assert.rejects(closed.open({ text: "散歩" }), { code: "cancelled" });
console.log("共有の SDK を検証しました");
