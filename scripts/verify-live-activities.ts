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

await LiveActivities.start("lesson", { title: "数学", actions: [{ id: "present", label: "出席" }] }, {
	startsAt: endsAt, alert: { title: "授業が始まります" },
});
const scheduled = host.calls.filter((call) => call.method === "start")[1];

assert.equal(scheduled.args.startsAt, endsAt.getTime());
assert.equal(scheduled.args.content.actions[0].id, "present");
const pressed: string[] = [];
const stopActions = LiveActivities.onAction((event) => pressed.push(event.actionId));

host.emit("liveActivities", "action", { eventId: "e1", actionId: "present" });
// 送り直された同じ出来事は、二度渡さない。
host.emit("liveActivities", "action", { eventId: "e1", actionId: "present" });
stopActions();
await LiveActivities.completeAction("e1");
assert.deepEqual(pressed, ["present"]);

console.log("ライブアクティビティの SDK を検証しました");
