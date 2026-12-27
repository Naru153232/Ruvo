/**
 * センサーと歩数 (ruvo/motion) の SDK を代役のホストで検証する。
 * 実行例: node --experimental-strip-types scripts/verify-motion.ts
 */
import assert from "node:assert/strict";
import { installNativeHost } from "./lib/native-host.ts";
import { Motion } from "../packages/ruvo/src/device/motion.ts";

const host = installNativeHost(["motion"], (call) => {
	if (call.method === "pedometerQuery") {
		return { start: call.args.start, end: call.args.end, steps: 1200, distance: 800, floorsAscended: null, floorsDescended: null };
	}

	return null;
});
const values: number[] = [];
const stop = Motion.watch("accelerometer", (value) => values.push(value.x), { interval: 50 });

await Promise.resolve();
host.emit("motion", "accelerometer", { x: 0.5, y: 0, z: -1 });
host.emit("motion", "gyroscope", { x: 9, y: 9, z: 9 });
assert.deepEqual(values, [0.5]);
stop();
await new Promise((resolve) => setTimeout(resolve, 0));
assert.deepEqual(host.calls.map((call) => call.method), ["start", "stop"]);
assert.equal(host.calls[0].args.interval, 50);

const steps = await Motion.pedometer(new Date(0), new Date(1000));

assert.equal(steps.steps, 1200);
assert.ok(steps.start instanceof Date);

console.log("センサーの SDK を検証しました");
