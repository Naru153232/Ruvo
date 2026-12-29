// `Screen` の `animation` が画面のクラスになり、戻る画面が消えるまで残ることを検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { Router, Screen, router } = await import("ruvo/router");
const { runtime } = await import("ruvo/runtime");
const { clock } = await import("ruvo/timer");

/** 指定した時間だけ待つ。 */
const wait = (ms = 0) => new Promise((done) => setTimeout(done, ms));
const page = () => jsx("view", {});
const pages = () => host.root!.children.map((node) => String(node.props.class ?? ""));

/** Router が画面ごとに保つ中身と動きの件数を、順序に依存せず調べる。 */
function cacheSizes(): number[] {
	assert.equal(runtime.tree?.kind, "group");
	const sizes: number[] = [];

	for (const hook of runtime.tree.hooks.values()) {
		if (hook.kind === "state" && hook.value instanceof Map) {
			sizes.push(hook.value.size);
		}
	}

	return sizes.sort((a, b) => a - b);
}

test("A screen enters and leaves with its animation", async () => {
	render(jsx(Router, {
		history: false,
		children: [
			jsx(Screen, { path: "/", component: page }),
			jsx(Screen, { path: "/next", component: page, animation: "zoom", animationDuration: 50 }),
		],
	}));
	router.push("/next");
	await wait();
	assert.match(pages()[1], /ruvo-screen-zoom/);
	router.back();
	await wait();
	assert.match(pages()[1], /ruvo-screen-zoom ruvo-transition ruvo-leaving/);
	assert.deepEqual(cacheSizes(), [2, 2]);
	await wait(100);
	assert.equal(pages().length, 1);
	assert.deepEqual(cacheSizes(), [1, 1]);
});

test("animation none removes the screen at once", async () => {
	render(jsx("view", {}));
	render(jsx(Router, {
		history: false,
		animation: "none",
		children: [
			jsx(Screen, { path: "/", component: page }),
			jsx(Screen, { path: "/next", component: page }),
		],
	}));
	router.push("/next");
	await wait();
	router.back();
	await wait();
	assert.equal(pages().length, 1);
});

test("A pushed screen keeps the previous one underneath while it enters", async () => {
	render(jsx("view", {}));
	render(jsx(Router, {
		history: false,
		animationDuration: 50,
		children: [
			jsx(Screen, { path: "/", component: page }),
			jsx(Screen, { path: "/next", component: page }),
		],
	}));
	router.push("/next");
	await wait();
	assert.match(pages()[0], /ruvo-under/);
	assert.match(pages()[1], /ruvo-transition/);
	await wait(100);
	assert.doesNotMatch(pages().join(" "), /ruvo-transition/);
});

test("A drag from the edge brings the previous screen back", async () => {
	render(jsx("view", {}));
	render(jsx(Router, {
		history: false,
		animation: "none",
		gestureEnabled: true,
		children: [
			jsx(Screen, { path: "/", component: page }),
			jsx(Screen, { path: "/next", component: page }),
		],
	}));
	router.push("/next");
	await wait();

	/** 左端から指を動かして離す。 */
	const touch = (type: string, x: number) => host.emit(host.root!.id, `pointer${type}`, {
		pointerId: 1, pointerType: "touch", x, y: 100, offsetX: x, offsetY: 100, pressure: 0,
	});

	host.emit(host.root!.id, "layout", { x: 0, y: 0, width: 300, height: 600 });
	touch("down", 5);
	touch("move", 40);
	touch("move", 250);
	await wait();
	assert.match(pages()[0], /ruvo-under/);
	touch("up", 250);
	await wait(300);
	assert.equal(pages().length, 1);
});

/** 履歴同期と出入りの動きを使わない Router を作る。 */
function start(): void {
	render(jsx(Router, {
		history: false,
		animation: "none",
		gestureEnabled: true,
		children: ["/", "/next", "/new"].map((path) => jsx(Screen, { path, component: page })),
	}));
}

test("往復と置き換えを 1,000 回ずつ繰り返しても閉じた画面の動きは残らない", () => {
	render(null);
	start();

	for (let i = 0; i < 1_000; i++) {
		router.push("/next");
		router.back();
		router.replace(i % 2 ? "/" : "/new");
		host.batches.length = 0;
	}

	assert.equal(router.snapshot().tabs[0]!.stack.length, 1);
	assert.deepEqual(cacheSizes(), [1, 1]);
});

test("スワイプを終えた Router を外したら、古い終了通知で次の Router に戻らない", (t) => {
	const timers = new Map<number, () => void>();

	t.mock.method(clock, "setTimeout", (run: () => void, delay: number) => {
		assert.equal(delay, 200);
		timers.set(0, run);
		return 0;
	});
	t.mock.method(clock, "clearTimeout", (id: number) => timers.delete(id));
	render(null);
	start();
	router.push("/next");
	host.emit(host.root!.id, "layout", { x: 0, y: 0, width: 300, height: 600 });

	for (const [type, x] of [["down", 5], ["move", 40], ["move", 250], ["up", 250]] as const) {
		host.emit(host.root!.id, `pointer${type}`, {
			pointerId: 1, pointerType: "touch", x, y: 100, offsetX: x, offsetY: 100, pressure: 0,
		});
	}

	const late = timers.get(0);

	assert.ok(late);
	render(null);
	assert.equal(timers.size, 0);
	start();
	router.push("/new");
	late();
	assert.equal(router.current, "/new");
	assert.equal(router.snapshot().tabs[0]!.stack.length, 2);
});
