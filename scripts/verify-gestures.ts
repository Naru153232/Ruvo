/**
 * 拡大と回転の通知とペンの値が、SDK からアプリの処理へそのまま届くことを確かめる。
 * 使い方: node --experimental-strip-types scripts/verify-gestures.ts
 */
import assert from "node:assert/strict";
import { installMockHost } from "../packages/velix/test/mock-host.ts";

const host = installMockHost();
const { render } = await import("../packages/velix/src/index.ts");
const { jsx } = await import("../packages/velix/src/jsx-runtime.ts");

const seen: string[] = [];
const pens: number[][] = [];

render(
	jsx("view", {
		onGestureStart: (event: { preventDefault(): void; scale: number }) => {
			seen.push(`start ${event.scale}`);
			event.preventDefault();
		},
		onGestureChange: (event: { scale: number; rotation: number }) => {
			seen.push(`change ${event.scale} ${event.rotation}`);
		},
		onGestureEnd: () => void seen.push("end"),
		onPointerDown: (event: { pressure: number; tiltX: number; tiltY: number }) => {
			pens.push([event.pressure, event.tiltX, event.tiltY]);
		},
	}),
);

assert(host.root);

const id = host.root.id;

assert(host.emit(id, "gesturestart", { x: 5, y: 5, scale: 1, rotation: 0 }), "使うと答える");
host.emit(id, "gesturechange", { x: 5, y: 5, scale: 2, rotation: 30 });
host.emit(id, "gestureend", { x: 5, y: 5, scale: 2, rotation: 30 });
assert.deepEqual(seen, ["start 1", "change 2 30", "end"]);

host.emit(id, "pointerdown", { pointerType: "pen", pressure: 0.5, tiltX: 10, tiltY: -20 });
assert.deepEqual(pens, [[0.5, 10, -20]]);

console.log("拡大と回転、ペンの値を確認しました。");
