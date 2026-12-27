/**
 * 端末とアプリの状態 (ruvo/system) の SDK を代役のホストで検証する。
 * 実行例: node --experimental-strip-types scripts/verify-system.ts
 */
import assert from "node:assert/strict";
import { installNativeHost } from "./lib/native-host.ts";
import { System } from "../packages/ruvo/src/device/system.ts";

const host = installNativeHost(["system"], (call) => {
	switch (call.method) {
		case "battery":
			return { level: 0.5, state: "charging" };
		case "openURL":
			return call.args.url.startsWith("https:") ? null : { error: "invalid" };
		default:
			return null;
	}
});

assert.deepEqual(await System.battery(), { level: 0.5, state: "charging" });
await assert.rejects(System.openURL("https://example.com"), { code: "denied" });
host.press();
await System.openURL("https://example.com");
host.press();
await assert.rejects(System.openURL("javascript:alert(1)"), { code: "invalid" });

const states: boolean[] = [];
const stop = System.onConnectivityChange((value) => states.push(value.connected));

host.emit("system", "connectivity", { connected: false, expensive: false, constrained: false, interfaces: [] });
stop();
await new Promise((resolve) => setTimeout(resolve, 0));
assert.deepEqual(states, [false]);
assert.deepEqual(host.calls.filter((call) => call.method.endsWith("watch")).map((call) => call.method), ["watch", "unwatch"]);

console.log("端末の状態の SDK を検証しました");

// ブラウザでは、ない機能は unavailable になり、ネイティブは呼ばない。
(globalThis as any).__ruvo.hostInfo.name = "web";
host.reset();
await assert.rejects(System.app(), { code: "unavailable" });
await assert.rejects(System.brightness(), { code: "unavailable" });
assert.equal(typeof (await System.device()).timeZone, "string");
assert.equal(host.calls.length, 0);

console.log("Web の端末の状態を検証しました");
