/**
 * 触覚の引数の検査と、ホストがない場合の失敗を確かめる。端末は振動させない。
 * 実行例: node --experimental-strip-types scripts/verify-haptics.ts
 */
import assert from "node:assert/strict";
import { Haptics } from "../packages/ruvo/src/device/haptics.ts";

assert.equal(Haptics.isAvailable(), false);
await assert.rejects(Haptics.selection(), { code: "unavailable" });
await assert.rejects(Haptics.notification("success"), { code: "unavailable" });
await assert.rejects(Haptics.notification("heavy" as never), { code: "invalid" });
await assert.rejects(Haptics.impact("error" as never), { code: "invalid" });
console.log("触覚の SDK を検証しました");
