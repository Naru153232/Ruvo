// 操作部品に足した props が、通知と見た目の指定になることを検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render, Checkbox, Progress, Slider, Spinner, Switch } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

test("Switch accepts the React Native names and colors", () => {
	const seen: boolean[] = [];

	render(jsx(Switch, {
		value: true,
		onValueChange: (next: boolean) => seen.push(next),
		trackColor: { true: "#0f0" },
		thumbColor: "#000",
	}));

	const mark = host.root!.children[0];

	assert.equal(host.root!.props["aria-checked"], true);
	assert.equal(mark.props.style, "background-color: #0f0");
	assert.equal(mark.children[0].props.style, "background-color: #000");
	assert.equal(host.root!.props.value, undefined);
	host.emit(host.root!.id, "click");
	assert.deepEqual(seen, [false]);
});

test("Checkbox colors only the checked mark", () => {
	render(jsx(Checkbox, { checked: false, color: "#f00" }));
	assert.equal(host.root!.children[0].props.style, undefined);

	render(jsx(Checkbox, { checked: true, color: "#f00" }));
	assert.equal(
		host.root!.children[0].props.style,
		"border-color: #f00; background-color: #f00",
	);
});

test("Slider keeps the value inside the limits and reports the gesture", () => {
	const seen: string[] = [];

	render(jsx(Slider, {
		value: 50,
		upperLimit: 60,
		onSlidingStart: (value: number) => seen.push(`start ${value}`),
		onValueChange: (value: number) => seen.push(`change ${value}`),
		onSlidingComplete: (value: number) => seen.push(`end ${value}`),
	}));

	const pointer = { pointerId: 1, offsetX: 90, offsetY: 0, width: 100, height: 24 };

	host.emit(host.root!.id, "pointerdown", pointer);
	host.emit(host.root!.id, "pointerup", pointer);
	assert.deepEqual(seen, ["start 50", "change 60", "end 60"]);
});

test("Slider picks from values and reports the value itself", () => {
	const seen: string[] = [];

	render(jsx(Slider, {
		values: ["S", "M", "L", "XL"],
		value: "M",
		upperLimit: "L",
		onValueChange: (value: string) => seen.push(value),
		onSlidingComplete: (value: string) => seen.push(`end ${value}`),
	} as never));

	assert.equal(host.root!.props["aria-valuetext"], "M");
	assert.equal(host.root!.props["aria-valuenow"], 1);

	const pointer = { pointerId: 1, offsetX: 100, offsetY: 0, width: 100, height: 24 };

	host.emit(host.root!.id, "pointerdown", pointer);
	host.emit(host.root!.id, "pointerup", pointer);
	assert.deepEqual(seen, ["L", "end L"]);
});

test("Progress takes a ratio, and hides the value while indeterminate", () => {
	render(jsx(Progress, { progress: 0.25, max: 8 }));
	assert.equal(host.root!.props["aria-valuenow"], 2);

	render(jsx(Progress, { indeterminate: true }));
	assert.equal(host.root!.props["aria-valuenow"], undefined);
	assert.match(String(host.root!.children[0].props.class), /ruvo-progress-indeterminate/);
});

test("Spinner resizes and stops", () => {
	render(jsx(Spinner, { size: "large", animating: false }));
	assert.equal(
		host.root!.props.style,
		"width: 36px; height: 36px; border-radius: 18px; animation: none; visibility: hidden",
	);
});
