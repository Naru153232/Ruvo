/**
 * Windows だけの機能 (ruvo/windows) の SDK を代役のホストで検証する。OS の動作は実機が必要。
 * 実行例: node --experimental-strip-types scripts/verify-windows-features.ts
 */
import assert from "node:assert/strict";
import { installNativeHost } from "./lib/native-host.ts";
import { Windows } from "../packages/ruvo/src/device/windows.ts";

const host = installNativeHost(["windows"], (call) => {
	switch (call.method) {
		case "accentColor":
			return "#0078d4";
		case "associateFile":
			return call.args.extension === "exe" ? { error: "invalid" } : null;
		default:
			return null;
	}
});

assert.equal(Windows.isAvailable(), true);
assert.equal(await Windows.accentColor(), "#0078d4");
await Windows.setProgress(0.5);
await assert.rejects(Windows.associateFile({ extension: "exe", description: "x" }), { code: "invalid" });
assert.deepEqual(host.calls[1], {
	module: "windows", method: "setProgress", args: { value: 0.5, state: "normal" },
});

const chosen: string[] = [];
const stop = Windows.onTraySelect((id) => chosen.push(id));

host.emit("windows", "tray", "open");
stop();
host.emit("windows", "tray", "quit");
assert.deepEqual(chosen, ["open"]);

console.log("Windows の機能の SDK を検証しました");
