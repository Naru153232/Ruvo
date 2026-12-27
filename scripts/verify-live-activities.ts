/**
 * ライブアクティビティ (ruvo/live-activities) の SDK を代役のホストで検証する。
 * 実行例: node --experimental-strip-types scripts/verify-live-activities.ts
 */
import assert from "node:assert/strict";
import { installNativeHost } from "./lib/native-host.ts";
import { LiveActivities } from "../packages/ruvo/src/device/live-activities.ts";

const host = installNativeHost(["liveActivities"], (call) => (call.method === "start" ? { id: "a1" } : true));
const endsAt = new Date("2027-01-01T00:30:00Z");
const id = await LiveActivities.start("delivery", { title: "配達中", progress: 0.4, endsAt, symbol: "bicycle" }, { push: true });

assert.equal(id, "a1");
assert.equal(host.calls[0].args.content.endsAt, endsAt.getTime());
assert.equal(host.calls[0].args.push, true);
await LiveActivities.update(id, { title: "まもなく到着" }, { alert: { title: "到着します" } });
assert.equal(host.calls[1].args.alert.title, "到着します");
assert.equal(await LiveActivities.end(id, { dismissal: "immediate" }), true);

const tokens: string[] = [];
const stop = LiveActivities.onPushToken((event) => tokens.push(event.token));

host.emit("liveActivities", "pushToken", { id, token: "abcd" });
stop();
host.emit("liveActivities", "pushToken", { id, token: "ef01" });
assert.deepEqual(tokens, ["abcd"]);

console.log("ライブアクティビティの SDK を検証しました");
