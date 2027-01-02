// ruvo/rn-animated の予約の集約、表示先のない動きの停止、軽減、数値の扱いを検証する。
import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const queue = new Map<number, (ms: number) => void>();
let next = 0;
let time = 0;

Object.defineProperty(globalThis, "performance", { value: { now: () => time }, configurable: true });
Object.assign(globalThis, {
	/** 予約を手で進められるようにする。 */
	requestAnimationFrame(callback: (ms: number) => void): number {
		queue.set(next, callback);
		return next++;
	},
	/** 予約したコールバックを取り消す。 */
	cancelAnimationFrame(id: number): void {
		queue.delete(id);
	},
});

const { render } = await import("ruvo");
const { Animated } = await import("ruvo/rn-animated");
const { jsx } = await import("ruvo/jsx-runtime");

/** 予約済みのものだけを実行する。 */
function step(ms: number): void {
	time += ms;
	const callbacks = [...queue.values()];

	queue.clear();

	for (const callback of callbacks) {
		callback(time);
	}
}

test("同時の動きはフレーム予約を 1 件にまとめる", () => {
	const first = Animated.timing(new Animated.Value(0), { toValue: 1 });
	const second = Animated.timing(new Animated.Value(0), { toValue: 1 });

	first.start();
	second.start();
	assert.equal(queue.size, 1);
	first.stop();
	second.stop();
	assert.equal(queue.size, 0);
});

test("loop は値を見せる部品が消えると止まる", async () => {
	const value = new Animated.Value(0);
	const results: boolean[] = [];

	render(jsx(Animated.View, { style: { opacity: value } }));
	Animated.loop(Animated.timing(value, { toValue: 1, duration: 100 }))
		.start(({ finished }) => results.push(finished));
	await Promise.resolve();
	step(50);
	render(jsx("view", {}));
	await Promise.resolve();
	assert.deepEqual(results, [false]);
	assert.equal(queue.size, 0);
});

test("動きを減らすときはすぐに終点にし、loop は 1 回で終える", () => {
	const value = new Animated.Value(0);
	const results: boolean[] = [];

	host.emit(0, "viewport", { reducedMotion: true });
	Animated.loop(Animated.timing(value, { toValue: 1 }))
		.start(({ finished }) => results.push(finished));
	assert.deepEqual(results, [true]);
	assert.equal(queue.size, 0);
	host.emit(0, "viewport", { reducedMotion: false });
});

test("数値でなくなるばねは終点で終わり、0 以下の定数は例外にする", () => {
	const value = new Animated.Value(0);

	Animated.spring(value, { toValue: 1, stiffness: 1e12, damping: 10 }).start();

	for (let i = 0; i < 20 && queue.size; i++) {
		step(16);
	}

	assert.equal(queue.size, 0);
	assert.throws(() => Animated.spring(value, { toValue: 1, mass: 0 }).start(), /Mass/);
});
