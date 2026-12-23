// 時計とフレームを手で進め、数値補間、ばね、状態の寿命、OS の設定を検証する。
import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const queue = new Map<number, (ms: number) => void>();
let next = 0;
let time = 0;

Object.defineProperty(globalThis, "performance", { value: { now: () => time }, configurable: true });
Object.assign(globalThis, {
	/** 0 も正しい予約番号として扱えるようにする。 */
	requestAnimationFrame(callback: (ms: number) => void): number {
		queue.set(next, callback);
		return next++;
	},
	/** 予約したコールバックを取り消す。 */
	cancelAnimationFrame(id: number): void {
		queue.delete(id);
	},
});
const { animate, spring, render, state, Text, __velixStart } = await import("velix");
const { jsx } = await import("velix/jsx-runtime");

/** 予約済みのものだけを実行し、次の予約は次回に回す。 */
function step(ms: number): void {
	time += ms;
	const callbacks = [...queue.values()];

	queue.clear();

	for (const callback of callbacks) {
		callback(time);
	}
}

test("二つの状態の変更は同じフレームで一度だけ描画する", () => {
	const x = state(0);
	const y = state(10);

	render(jsx(() => jsx(Text, { children: x.value + "/" + y.value }), {}));
	host.batches.length = 0;
	animate(x, 100, { duration: 100 });
	animate(y, 30, { duration: 100, easing: "easeOut" });
	assert.equal(queue.size, 1);
	step(50);
	assert.equal(host.dump(), '<text>"50/25"</text>');
	assert.equal(host.batches.length, 1);
	step(70);
	assert.equal(host.dump(), '<text>"100/30"</text>');
	assert.equal(queue.size, 0);
});

test("中断、復帰、背面移行を越えて残りの時間だけ動く", () => {
	const x = state(0);
	const handle = animate(x, 10, { duration: 100 });

	step(20);
	handle.pause();
	assert.equal(queue.size, 0);
	step(500);
	handle.resume();
	step(20);
	assert.equal(x.value, 4);
	host.emit(0, "pause");
	step(1000);
	assert.equal(x.value, 4);
	host.emit(0, "resume");
	step(60);
	assert.equal(x.value, 10);
	assert.equal(queue.size, 0);
});

test("新しい動作、手で代入した値、古いハンドルの順序を保つ", () => {
	const x = state(1);
	const old = spring(x, 80);
	const current = animate(x, 51, { duration: 100 });

	old.finish();
	step(50);
	assert.equal(x.value, 26);
	x.value = 3;
	step(50);
	current.finish();
	assert.equal(x.value, 3);
	assert.equal(queue.size, 0);
	const end = spring(x, 2);

	end.finish();
	assert.equal(x.value, 2);
	animate(x, 0, { duration: 0 });
	assert.equal(x.value, 0);
	assert.equal(queue.size, 0);
});

test("弱い減衰、臨界減衰、強い減衰でばねは目標値に収束する", () => {
	for (const damping of [6, 20, 35]) {
		const x = state(0);

		spring(x, 100, { damping, stiffness: 100, mass: 1 });
		let peak = 0;

		for (let i = 0; i < 600 && queue.size; i++) {
			step(10);
			peak = Math.max(peak, x.value);
		}

		assert.equal(x.value, 100);
		assert.equal(peak > 100, damping < 20);
		assert.equal(queue.size, 0);
	}
});

test("フレーム数の異なるばねも同じ時刻の値は等しい", () => {
	const x = state(2);
	const first = spring(x, 200);

	step(200);
	const sample = x.value;

	first.cancel();
	const y = state(2);
	const second = spring(y, 200);

	for (let i = 0; i < 20; i++) {
		step(10);
	}

	assert.equal(y.value, sample);
	second.cancel();
	assert.equal(queue.size, 0);
});

test("動きを減らす設定の変更は実行中にも新規の動作にも適用される", () => {
	const x = state(0);

	animate(x, 10);
	host.emit(0, "viewport", { reducedMotion: true });
	assert.equal(x.value, 10);
	spring(x, -3);
	assert.equal(x.value, -3);
	assert.equal(queue.size, 0);
	host.emit(0, "viewport", { reducedMotion: false });
});

test("画面の再評価と取り外しは以前の動作を解除する", () => {
	let move: () => void = () => {};

	/** 同じ位置と名前を持つコンポーネントで状態を再利用する。 */
	function screen(): ReturnType<typeof jsx> {
		const x = state(0);

		move = () => void animate(x, 100, { duration: 100 });
		return jsx(Text, { children: x.value });
	}
	__velixStart(screen, "App.tsx");
	move();
	step(50);
	__velixStart(() => screen(), "App.tsx");
	assert.equal(queue.size, 0);
	assert.equal(host.dump(), '<text>"50"</text>');
	move();
	render(jsx(Text, { children: "完了" }));
	assert.equal(queue.size, 0);
});

test("不正な値では今の動作を止めず、余計なフレームを作らない", () => {
	const x = state(1);
	const handle = animate(x, 2);

	assert.throws(() => animate(x, 3, { duration: -1 }), RangeError);
	assert.throws(() => animate(x, Infinity), RangeError);
	assert.throws(() => spring(x, 3, { mass: 0 }), RangeError);
	assert.throws(() => spring(x, 3, { damping: NaN }), RangeError);
	assert.equal(queue.size, 1);
	handle.finish();
	assert.equal(x.value, 2);
	assert.equal(queue.size, 0);
});
