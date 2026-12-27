/**
 * バックグラウンド処理 (ruvo/background-tasks) の SDK を代役のホストで検証する。
 * 実行例: node --experimental-strip-types scripts/verify-background-tasks.ts
 */
import assert from "node:assert/strict";
import { installNativeHost } from "./lib/native-host.ts";
import { BackgroundTasks } from "../packages/ruvo/src/device/background-tasks.ts";

const host = installNativeHost(["background"], (call) => (call.method === "complete" ? true : null));
const earliest = new Date("2027-01-01T03:00:00Z");

await BackgroundTasks.schedule("refresh", { earliest });
assert.deepEqual(host.calls[0].args, { kind: "refresh", earliest: earliest.getTime() });

const runs: string[] = [];

BackgroundTasks.onRun(async (run) => {
	runs.push(run.kind);
	assert.equal(await BackgroundTasks.complete(run.runId), true);
});
host.emit("background", "run", { runId: "1", kind: "refresh" });
await new Promise((resolve) => setTimeout(resolve, 0));
assert.deepEqual(runs, ["refresh"]);
assert.equal(host.calls.at(-1)!.args.runId, "1");

console.log("バックグラウンド処理の SDK を検証しました");
