/**
 * カレンダーとリマインダー (ruvo/calendar) の SDK を代役のホストで検証する。
 * 実行例: node --experimental-strip-types scripts/verify-calendar.ts
 */
import assert from "node:assert/strict";
import { installNativeHost } from "./lib/native-host.ts";
import { Calendar } from "../packages/ruvo/src/device/calendar.ts";

const start = new Date("2027-01-05T10:00:00Z");
const end = new Date("2027-01-05T11:00:00Z");
const host = installNativeHost(["calendar"], (call) => {
	switch (call.method) {
		case "events":
			return [{ id: "e1", calendarId: "k", title: "会議", start: call.args.start, end: call.args.end, allDay: false, location: null, notes: null, url: null }];
		case "createEvent":
			return { id: "e2" };
		case "reminders":
			return [{ id: "r1", calendarId: "k", title: "牛乳", due: null, completed: false, completedAt: null, priority: 0, notes: null }];
		default:
			return true;
	}
});

const events = await Calendar.events(start, end);

assert.equal(events[0].start.getTime(), start.getTime());
assert.ok(events[0].end instanceof Date);
assert.deepEqual(await Calendar.createEvent({ title: "会議", start, end, alarms: [10] }), { id: "e2" });
assert.equal(host.calls.at(-1)!.args.start, start.getTime());
await assert.rejects(Calendar.createEvent({ title: "", start, end }), { code: "invalid" });

const reminders = await Calendar.reminders({ completed: false });

assert.equal(reminders[0].due, null);
assert.equal(host.calls.at(-1)!.args.entity, "reminder");
assert.equal(await Calendar.removeEvent("e1", { future: true }), true);

console.log("カレンダーの SDK を検証しました");
