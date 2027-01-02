// 選ぶ部品、メニュー、通知に足した props を検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render, DatePicker, FeedbackHost, Tabs, showToast } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

test("Tabs disables an item and styles the selected one", () => {
	render(jsx(Tabs, {
		items: [{ value: "a", label: "A" }, { value: "b", label: "B", disabled: true }],
		value: "a",
		tabStyle: { color: "red" },
		activeTabStyle: { color: "blue" },
	}));

	const [first, second] = host.root!.children[0].children;

	assert.equal(first.props.style, "color: red; color: blue");
	assert.equal(second.props.style, "color: red");
	assert.equal(second.props.disabled, true);
});

test("DatePicker keeps the date inside the range", async () => {
	const seen: string[] = [];

	render(jsx(DatePicker, {
		value: "2026-03-20",
		minimumDate: "2026-03-10",
		maximumDate: new Date(2027, 0, 5),
		onValueChange: (next: string) => seen.push(next),
	}));

	const trigger = () => host.root!.children[2].children[0];

	host.emit(trigger().id, "click", { x: 0, y: 0 });
	const request = host.batches.flat().reverse().find((op) => op[0] === "command" && op[2] === "measure");
	assert.ok(request);
	host.emit(request[1], "measured", { token: request[3], x: 20, y: 30, pageX: 20, pageY: 30, width: 100, height: 40 });
	await new Promise((resolve) => setTimeout(resolve, 0));

	const list = host.root!.children[2].children[1].children[0];

	host.emit(list.children[0].id, "click");
	assert.deepEqual(seen, ["2026-03-10"]);
});

test("showToast places the toast and can remove it", async () => {
	render(jsx(FeedbackHost, {}));

	const hide = showToast("保存しました", { position: "top" });

	await new Promise((done) => setTimeout(done, 0));
	assert.match(String(host.root!.children[0].props.class), /ruvo-toast-top/);
	hide();
	await new Promise((done) => setTimeout(done, 0));
	assert.match(String(host.root!.children[0].props.class), /ruvo-leaving/);
	await new Promise((done) => setTimeout(done, 250));
	assert.equal(host.root!.children.length, 0);
});
