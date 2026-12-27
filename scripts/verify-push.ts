/**
 * プッシュ通知の端末トークン (ruvo/push) の SDK を代役のホストで検証する。
 * 実行例: node --experimental-strip-types scripts/verify-push.ts
 */
import assert from "node:assert/strict";
import { installNativeHost } from "./lib/native-host.ts";
import { Push } from "../packages/ruvo/src/device/push.ts";

const host = installNativeHost(["push"], (call) => (call.method === "register" ? { token: "00ff" } : false));

assert.equal(await Push.register(), "00ff");
assert.equal(await Push.isRegistered(), false);

const tokens: string[] = [];

Push.onToken((token) => tokens.push(token));
host.emit("push", "token", { token: "abcd" });
assert.deepEqual(tokens, ["abcd"]);

console.log("プッシュ通知の SDK を検証しました");
