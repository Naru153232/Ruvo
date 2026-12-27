/**
 * 評価の依頼 (ruvo/app-review) の SDK を代役のホストで検証する。
 * 実行例: node --experimental-strip-types scripts/verify-app-review.ts
 */
import assert from "node:assert/strict";
import { installNativeHost } from "./lib/native-host.ts";
import { AppReview } from "../packages/ruvo/src/device/app-review.ts";

const host = installNativeHost(["review"], () => null);

await assert.rejects(AppReview.request(), { code: "denied" });
host.press();
await AppReview.request();
assert.deepEqual(host.calls, [{ module: "review", method: "request", args: null }]);

console.log("評価の依頼の SDK を検証しました");
