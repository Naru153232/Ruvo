/**
 * 端末のイベント (ruvo/events) の SDK を代役のホストで検証する。
 * 実行例: node --experimental-strip-types scripts/verify-events.ts
 */
import assert from "node:assert/strict";
import { installNativeHost } from "./lib/native-host.ts";
import { Device } from "../packages/ruvo/src/device/events.ts";

const host = installNativeHost(["system", "motion"], () => null);
const levels: unknown[] = [];
const late: unknown[] = [];
const battery = { level: 0.5, state: "charging" as const };

const first = Device.on("battery", (value) => levels.push(value));

host.emit("system", "battery", battery);

const second = Device.on("battery", (value) => late.push(value));

assert.deepEqual(levels, [battery]);
assert.deepEqual(late, [battery]);
first();
second();

let shaken = 0;
const tilts: unknown[] = [];
const stopShake = Device.on("shake", () => shaken++);
const stopTilt = Device.on("tilt", (value) => tilts.push(value));

host.emit("motion", "accelerometer", { x: 3, y: 0, z: 0 });
host.emit("motion", "accelerometer", { x: 3, y: 0, z: 0 });
host.emit("motion", "deviceMotion", { attitude: { roll: 1, pitch: 2, yaw: 3 }, heading: null });
stopShake();
stopTilt();
await new Promise((resolve) => setTimeout(resolve, 0));

assert.equal(shaken, 1);
assert.deepEqual(tilts, [{ roll: 1, pitch: 2, yaw: 3 }]);
assert.deepEqual(
	host.calls.map((call) => `${call.module}.${call.method}`),
	["system.watch", "system.unwatch", "motion.start", "motion.start", "motion.stop", "motion.stop"],
);
console.log("端末のイベントの SDK を検証しました");
