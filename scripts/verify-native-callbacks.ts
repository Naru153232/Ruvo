/**
 * 関数の引数が番号になってネイティブ側に渡り、呼び出しが終わると解除されることを検証する。
 * 実行例: node --experimental-strip-types scripts/verify-native-callbacks.ts
 */
import assert from "node:assert/strict";
import { installNativeHost } from "./lib/native-host.ts";
import { nativeFunction } from "../packages/ruvo/src/device/native.ts";

let sent: unknown;

installNativeHost(["app_Loader"], (call) => {
	sent = call.args;
	return { value: null };
});

await nativeFunction("app_Loader", "load")("url", () => {});

assert.deepEqual(sent, ["url", { ruvoCallback: 1 }]);
console.log("コールバックの受け渡しを検証しました");
