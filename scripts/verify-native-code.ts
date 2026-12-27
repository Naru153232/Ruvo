/**
 * アプリのネイティブコードの呼び出し口 (ruvo/native) と、Windows の常駐の呼び出しを、代役のホストで
 * 検証する。各言語のコンパイルと OS の動作は実機が必要。
 * 実行例: node --experimental-strip-types scripts/verify-native-code.ts
 */
import assert from "node:assert/strict";
import { installNativeHost } from "./lib/native-host.ts";
import { nativeEvents, nativeFunction } from "../packages/ruvo/src/device/native.ts";
import { Windows } from "../packages/ruvo/src/device/windows.ts";

const host = installNativeHost(["app_Greeter", "windows"], (call) => {
	switch (call.method) {
		case "hello":
			return { value: `Hello, ${call.args[0]}` };
		default:
			return null;
	}
});

const hello = nativeFunction("app_Greeter", "hello");

assert.equal(await hello("Ruvo"), "Hello, Ruvo");
assert.deepEqual(host.calls[0], { module: "app_Greeter", method: "hello", args: ["Ruvo"] });

const seen: number[] = [];
const stop = nativeEvents("app_Greeter")<number>("tick", (count) => seen.push(count));

host.emit("app_Greeter", "tick", 1);
stop();
host.emit("app_Greeter", "tick", 2);
assert.deepEqual(seen, [1]);

host.reset();
await Windows.setKeepRunning(true);
await Windows.showWindow();
await Windows.quit();
assert.deepEqual(host.calls.map((call) => call.method), ["setKeepRunning", "showWindow", "quit"]);

console.log("ネイティブコードの呼び出し口を検証しました");
