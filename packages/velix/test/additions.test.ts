// 続きの読み込み、外部の値の購読、読み込み結果の削除、Icon の名前を検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
(globalThis as any).__velix.viewport = { width: 100, height: 200, scale: 2 };
const { render, createResource, Icon, VirtualList, Suspense } = await import("velix");
const { useSyncExternalStore } = await import("velix/react");
const { jsx } = await import("velix/jsx-runtime");

/** 予約した描画と effect が終わるまで待つ。 */
const settle = () => new Promise((resolve) => setTimeout(resolve, 20));

test("VirtualList reports the end once per item count", async () => {
	let calls = 0;
	const list = (count: number) => jsx(VirtualList<number>, {
		items: Array.from({ length: count }, (_, index) => index),
		itemSize: 100,
		height: 200,
		renderItem: (item: number) => jsx("text", { children: String(item) }),
		onEndReached: () => calls++,
		empty: jsx("text", { children: "none" }),
	});

	render(list(2));
	await settle();
	render(list(2));
	await settle();
	assert.equal(calls, 1);

	render(list(50));
	await settle();
	assert.equal(calls, 1);

	render(list(0));
	await settle();
	assert.match(host.dump(), /none/);
});

test("VirtualList follows negative positions of reversed lists", async () => {
	render(jsx(VirtualList<number>, {
		items: Array.from({ length: 100 }, (_, index) => index),
		itemSize: 100,
		height: 200,
		style: "flex-direction: column-reverse",
		renderItem: (item: number) => jsx("text", { children: `row ${item}` }),
	}));
	await settle();

	const list = host.find((node) => String(node.props.class).includes("velix-virtual-list"));

	host.emit(list.id, "scroll", { left: 0, top: -5000 });
	await settle();
	assert.match(host.dump(), /"row 51"/);
	assert.doesNotMatch(host.dump(), /"row 0"/);
});

test("useSyncExternalStore redraws when the store changes", async () => {
	let value = "a";
	const listeners = new Set<() => void>();
	const subscribe = (notify: () => void) => {
		listeners.add(notify);
		return () => listeners.delete(notify);
	};

	/** 外の値を表示する。 */
	function Shown() {
		return jsx("text", { children: useSyncExternalStore(subscribe, () => value) });
	}

	render(jsx(Shown, {}));
	await settle();
	value = "b";
	listeners.forEach((notify) => notify());
	await settle();
	assert.match(host.dump(), /"b"/);

	render(jsx("view", {}));
	await settle();
	assert.equal(listeners.size, 0);
});

test("a removed resource is loaded again", async () => {
	let loads = 0;
	const resource = createResource(async () => ++loads);

	/** 読み込んだ回数を表示する。 */
	const Shown = () => jsx("text", { children: resource.read() });

	render(jsx(Suspense, { fallback: "wait", children: jsx(Shown, {}) }));
	await settle();
	resource.remove();
	await settle();
	assert.equal(loads, 2);
	assert.match(host.dump(), /"2"/);
});

test("Icon accepts aria-label as its name", async () => {
	render(jsx(Icon, { src: "a.png", "aria-label": "search" }));
	await settle();
	assert.match(host.dump(), /alt=search/);
	assert.doesNotMatch(host.dump(), /aria-hidden=true/);
});
