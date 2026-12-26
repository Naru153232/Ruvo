// Pressable、PanResponder、Button の属性を検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { Button, PanResponder, Pressable, render, View } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

const root = () => host.root!;

/** 触れた点の通知を送る。 */
function touch(type: string, x: number, timestamp: number, pointerId = 1): unknown {
	const point = { pointerId, pointerType: "touch", x, y: 0, offsetX: x, offsetY: 0, timestamp };

	return host.emit(root().id, `pointer${type}`, point);
}

test("Pressable は状態から見た目と中身を作る", () => {
	const seen: string[] = [];

	render(jsx(Pressable, {
		onPressIn: () => seen.push("in"),
		onPress: () => seen.push("press"),
		style: ({ pressed }: any) => ({ opacity: pressed ? 0.5 : 1 }),
		children: ({ hovered, focused }: any) => `${hovered} ${focused}`,
	} as any));
	assert.equal(root().props.accessible, true);
	assert.equal(root().props.focusable, true);
	assert.equal(root().props.style, "opacity: 1");

	host.emit(root().id, "pressin", {});
	host.emit(root().id, "pointerenter", {});
	host.emit(root().id, "focus", {});
	assert.equal(root().props.style, "opacity: 0.5");
	assert.match(host.dump(), /true true/);

	host.emit(root().id, "pressout", {});
	host.emit(root().id, "pointerleave", {});
	host.emit(root().id, "blur", {});
	host.emit(root().id, "click", {});
	assert.equal(root().props.style, "opacity: 1");
	assert.match(host.dump(), /false false/);
	assert.deepEqual(seen, ["in", "press"]);
});

test("状態を使わない Pressable は、押しても描き直さない", () => {
	render(jsx(Pressable, { children: "押す" } as any));
	host.batches.length = 0;
	host.emit(root().id, "pressin", {});
	assert.equal(host.batches.length, 0);
});

test("PanResponder は動いた量と速さを数える", () => {
	const seen: unknown[] = [];
	const log = (name: string) => (_: unknown, { x0, dx, vx, moveX }: any) =>
		void seen.push([name, x0, dx, vx, moveX]);
	const pan = PanResponder.create({
		onMoveShouldSetPanResponder: (_, { dx }) => Math.abs(dx) > 5,
		onPanResponderGrant: log("grant"),
		onPanResponderMove: log("move"),
		onPanResponderRelease: log("release"),
	});

	render(jsx(View, pan.panHandlers as any));
	touch("down", 10, 1000);
	touch("move", 12, 1010);
	touch("move", 20, 1020);
	touch("move", 40, 1040);
	touch("up", 40, 1050);

	assert.deepEqual(seen, [
		["grant", 20, 0, 0.8, 20],
		["move", 20, 0, 0.8, 20],
		["move", 20, 20, 1, 40],
		["release", 20, 20, 1, 40],
	]);
});

test("PanResponder は、指が増えたときの中心のずれを動きに数えない", () => {
	let moved = 0;
	const pan = PanResponder.create({
		onStartShouldSetPanResponder: () => true,
		onPanResponderMove: (_, { dx }) => void (moved = dx),
	});

	render(jsx(View, pan.panHandlers as any));
	touch("down", 0, 0);
	touch("down", 100, 10, 2);
	touch("move", 10, 20, 1);
	touch("up", 10, 30, 1);
	touch("up", 100, 40, 2);
	assert.equal(moved, 5);
});

test("Button は title と color でも書ける", () => {
	render(jsx(Button, { title: "送信", color: "#2563eb" } as any));
	assert.match(host.dump(), /送信/);
	assert.match(String(root().props.style), /background-color: #2563eb/);

	render(jsx(Button, { children: "中身", title: "無視", style: { color: "red" } } as any));
	assert.match(host.dump(), /中身/);
	assert.equal(root().props.style, "color: red");
});
