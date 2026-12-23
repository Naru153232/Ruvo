/** 数値補間を使わない画面、遅延読み込み、差し替え後の予約の寿命を検査する。 */
import assert from "node:assert/strict";
import { test } from "node:test";
import type { Engine } from "velix/runtime";
import { installMockHost } from "./mock-host.ts";

test("背面で補間を読み込んだ後に実装を外すと、停止中のハンドルも再開できない", async () => {
	const host = installMockHost();
	const engine = (globalThis as typeof globalThis & { __velix: Engine }).__velix;
	const cleanups: Array<() => void> = [];

	engine.onDispose = (cleanup) => { cleanups.push(cleanup); };
	const frames = new Set<number>();
	let next = 0;

	Object.assign(globalThis, {
		/** 補間が不要な間はフレーム予約がないことを確認する。 */
		requestAnimationFrame(): number {
			frames.add(next);
			return next++;
		},
		/** 予約の中止を記録する。 */
		cancelAnimationFrame(id: number): void {
			frames.delete(id);
		},
	});
	const { state } = await import("velix/core");
	const { runtime } = await import("velix/runtime");

	assert.equal(runtime.motion, undefined);
	host.emit(0, "pause");
	const { animate, spring } = await import("velix/animation");

	assert.equal(cleanups.length, 1);
	const x = state(0);
	const running = animate(x, 100);
	const paused = spring(state(0), 50);

	paused.pause();
	assert.equal(frames.size, 0);
	host.emit(0, "resume");
	assert.equal(frames.size, 1);
	cleanups[0]();
	assert.equal(runtime.motion, undefined);
	assert.equal(frames.size, 0);
	paused.resume();
	running.finish();
	assert.equal(x.value, 0);
	assert.equal(frames.size, 0);
	assert.throws(() => animate(x, 10), /破棄/);
});
