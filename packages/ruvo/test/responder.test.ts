// 共通の属性の名前の変換、Responder、`onLayout`、`measure` を検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { Button, render, View } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

const root = () => host.root!;

/** 触れた点の通知を送る。 */
function touch(id: number, type: string, x: number, pointerId = 1): unknown {
	const point = { pointerId, pointerType: "touch", x, y: 0, offsetX: x, offsetY: 0, pressure: 0 };

	return host.emit(id, `pointer${type}`, point);
}

test("React Native の名前は aria の名前と形になり、aria が勝つ", () => {
	render(jsx(View, {
		accessibilityLabel: "無視",
		"aria-label": "閉じる",
		accessibilityHint: "画面を閉じます",
		accessibilityRole: "header",
		accessibilityState: { checked: "mixed", disabled: true },
		accessibilityValue: { min: 0, max: 10, now: 3 },
		importantForAccessibility: "no-hide-descendants",
		accessibilityLiveRegion: "none",
		hitSlop: { top: 4, left: 2 },
		pressRetentionOffset: 5,
		nativeID: "a",
		tabIndex: -1,
	} as any));

	assert.deepEqual(root().props, {
		"aria-label": "閉じる",
		"aria-description": "画面を閉じます",
		role: "heading",
		"aria-checked": "mixed",
		"aria-disabled": true,
		"aria-valuemin": 0,
		"aria-valuemax": 10,
		"aria-valuenow": 3,
		"aria-hidden": true,
		"aria-live": "off",
		hitSlop: "4 0 0 2",
		pressRetentionOffset: "5 5 5 5",
		id: "a",
		focusable: false,
	});

	render(jsx(View, {}));
	assert.deepEqual(root().props, {});
});

test("受け取る関数があることだけを知らせ、関数の差し替えでは何も送らない", () => {
	const seen: unknown[] = [];

	render(jsx(View, { onLayout: () => {}, onPressIn: () => {} }));
	host.batches.length = 0;
	render(jsx(View, {
		onLayout: (event: any) => seen.push(event.width, event.nativeEvent.layout),
		onPressIn: () => {},
	}));

	assert.equal(host.dump(), "<view onLayout=true onPressIn=true></view>");
	assert.equal(host.batches.length, 0);
	host.emit(root().id, "layout", { x: 1, y: 2, width: 3, height: 4 });
	assert.deepEqual(seen, [3, { x: 1, y: 2, width: 3, height: 4 }]);
});

test("onLayout と onPointerEnter は親に伝えず、onTouchStart は指だけで呼ぶ", () => {
	const seen: string[] = [];
	const log = (name: string) => () => seen.push(name);

	render(jsx(View, {
		onLayout: log("親"),
		onTouchStart: log("touch"),
		onPointerDown: log("pointer"),
		children: jsx(View, { onLayout: log("子"), onHoverIn: log("hover") }),
	}));

	const child = root().children[0]!.id;

	host.emit(child, "layout", {});
	host.emit(child, "pointerenter", {});
	touch(child, "down", 0);
	touch(child, "up", 0);
	host.emit(child, "pointerdown", { pointerType: "mouse", pointerId: 0 });
	host.emit(child, "pointerup", { pointerType: "mouse", pointerId: 0 });
	assert.deepEqual(seen, ["子", "hover", "pointer", "touch", "pointer"]);
});

/** Responder の通知を記録する属性を作る。 */
function responder(seen: string[], name: string, wants: Record<string, unknown> = {}) {
	const events = ["Grant", "Reject", "Start", "Move", "End", "Release", "Terminate"];
	const props = events.map((event) => [`onResponder${event}`, () => seen.push(`${name} ${event}`)]);

	return { ...Object.fromEntries(props), ...wants };
}

test("触れた要素が受け持ち、離すまでの通知を受け取る", () => {
	const seen: string[] = [];

	render(jsx(View, {
		...responder(seen, "親", { onStartShouldSetResponder: () => true }),
		children: jsx(View, responder(seen, "子", { onStartShouldSetResponder: () => true })),
	}));

	const child = root().children[0]!.id;

	assert.equal(touch(child, "down", 0), true);
	touch(child, "move", 9);
	touch(child, "up", 9);
	assert.deepEqual(seen, ["子 Grant", "子 Start", "子 Move", "子 End", "子 Release"]);
});

test("外側の要素は動きで横取りでき、受け持つ要素は断れる", () => {
	for (const allows of [true, false]) {
		const seen: string[] = [];

		render(jsx(View, {
			...responder(seen, "親", { onMoveShouldSetResponder: () => true }),
			children: jsx(View, responder(seen, "子", {
				onStartShouldSetResponder: () => true,
				onResponderTerminationRequest: () => allows,
			})),
		}));

		const child = root().children[0]!.id;

		touch(child, "down", 0);
		touch(child, "move", 9);
		touch(child, "cancel", 9);
		assert.deepEqual(seen, allows
			? ["子 Grant", "子 Start", "子 Terminate", "親 Grant", "親 Move", "親 Terminate"]
			: ["子 Grant", "子 Start", "親 Reject", "子 Move", "子 Terminate"]);
	}
});

test("押す部品に触れても、外側は動くまで受け持たない", () => {
	const seen: string[] = [];

	render(jsx(View, {
		...responder(seen, "親", {
			onStartShouldSetResponder: () => true,
			onMoveShouldSetResponder: (event: any) => event.nativeEvent.pageX > 5,
		}),
		children: jsx(Button, { onPress: () => {} }),
	}));

	const button = root().children[0]!.id;

	assert.equal(touch(button, "down", 0), undefined);
	assert.equal(touch(button, "move", 3), undefined);
	assert.equal(touch(button, "move", 9), true);
	assert.deepEqual(seen, ["親 Grant", "親 Move"]);
	touch(button, "up", 9);
});

test("重ねた部品の中の指の操作は、外側の要素が取り上げない", () => {
	const seen: string[] = [];

	render(jsx(View, {
		onStartShouldSetResponderCapture: () => {
			seen.push("外側");
			return true;
		},
		children: jsx(View, {
			"data-ruvo-modal": true,
			children: jsx(View, { onPressIn: () => {} }),
		} as any),
	}));
	touch(root().children[0]!.children[0]!.id, "down", 0);
	touch(root().children[0]!.children[0]!.id, "up", 0);
	assert.deepEqual(seen, []);
});

test("スクロールの位置は、動いた要素だけに届く", () => {
	const seen: string[] = [];
	const names = ["onScroll", "onMomentumScrollBegin", "onMomentumScrollEnd"];
	const listen = (name: string) =>
		Object.fromEntries(names.map((key) => [key, () => seen.push(`${name} ${key}`)]));

	render(jsx(View, { ...listen("外"), children: jsx(View, listen("中")) } as any));

	for (const type of ["scroll", "momentumscrollbegin", "momentumscrollend"]) {
		host.emit(root().children[0]!.id, type, { left: 0, top: 5 });
	}

	assert.deepEqual(seen, names.map((name) => `中 ${name}`));
});
