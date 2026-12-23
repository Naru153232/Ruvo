// フォームと進行状況の部品が、役割と状態を持つ View になることを検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render, Checkbox, Progress, Radio, Spinner, Switch } = await import("velix");
const { jsx } = await import("velix/jsx-runtime");

test("Checkbox and Switch report the opposite value when pressed", () => {
	for (const [component, role] of [
		[Checkbox, "checkbox"],
		[Switch, "switch"],
	] as const) {
		const seen: boolean[] = [];
		const onChange = (checked: boolean) => seen.push(checked);

		render(jsx(component, { checked: false, onChange }));
		assert.equal(host.root!.props.role, role);
		assert.equal(host.root!.props["aria-checked"], false);
		assert.equal(host.root!.props.class, `velix-${role}`);
		host.emit(host.root!.id, "click");

		render(jsx(component, { checked: true, onChange }));
		assert.equal(host.root!.props["aria-checked"], true);
		assert.equal(host.root!.props.class, `velix-${role} velix-checked`);
		host.emit(host.root!.id, "click");

		assert.deepEqual(seen, [true, false]);
	}
});

test("Radio only selects, and the label follows the mark", () => {
	const seen: boolean[] = [];
	const onChange = (checked: boolean) => seen.push(checked);

	render(jsx(Radio, { checked: true, onChange }));
	host.emit(host.root!.id, "click");
	assert.deepEqual(seen, []);

	render(jsx(Radio, { checked: false, onChange, disabled: true, children: "A" }));
	host.emit(host.root!.id, "click");
	assert.deepEqual(seen, [true]);
	assert.equal(host.root!.props.disabled, true);
	assert.equal(host.root!.children[0].props.class, "velix-radio-mark");
	assert.equal(host.root!.children[1].text, "A");
});

test("Progress clamps the value and sizes the bar", () => {
	render(jsx(Progress, { value: 30, max: 60 }));
	assert.equal(host.root!.props.role, "progressbar");
	assert.equal(host.root!.props["aria-valuenow"], 30);
	assert.equal(host.root!.props["aria-valuemax"], 60);
	assert.equal(host.root!.children[0].props.style, "width: 50%");

	render(jsx(Progress, { value: 2 }));
	assert.equal(host.root!.props["aria-valuenow"], 1);
	assert.equal(host.root!.children[0].props.style, "width: 100%");

	render(jsx(Progress, { value: Number.NaN }));
	assert.equal(host.root!.children[0].props.style, "width: 0%");
});

test("Spinner is a progressbar without a value", () => {
	render(jsx(Spinner, { "aria-label": "読み込み中" }));
	assert.equal(
		host.dump(),
		"<view role=progressbar aria-label=読み込み中 class=velix-spinner>" +
			"<view class=velix-spinner-dot></view></view>",
	);
});
