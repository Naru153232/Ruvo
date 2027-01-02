// 日付と時刻の選択欄が、候補にない今の値も表示することを検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render, DatePicker, TimePicker } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

/** 部品の中の選択欄を開くボタン。 */
function triggers() {
	return host.root!.children.map((part) => part.children[0]);
}

/** 選択欄に表示している文字。 */
function labels(): (string | undefined)[] {
	return triggers().map((trigger) => trigger.children[0].text);
}

/** 起点の測定依頼に、ホストと同じ形で答える。 */
async function measured(): Promise<void> {
	const request = host.batches.flat().reverse().find((op) => op[0] === "command" && op[2] === "measure");
	assert.ok(request);
	host.emit(request[1], "measured", { token: request[3], x: 20, y: 30, pageX: 20, pageY: 30, width: 100, height: 40 });
	await new Promise((resolve) => setTimeout(resolve, 0));
}

test("TimePicker shows and lists a minute between the steps", async () => {
	render(jsx(TimePicker, { value: "10:07", minuteStep: 15 }));
	assert.deepEqual(labels(), ["10", "07"]);

	host.emit(triggers()[1].id, "click", { x: 0, y: 0 });
	await measured();

	const list = host.root!.children[1].children[1].children[0];

	assert.deepEqual(list.children.map((row) => row.children[0].text), ["00", "07", "15", "30", "45"]);
});

test("DatePicker shows a year outside the range", () => {
	render(jsx(DatePicker, { value: "1990-05-06", minYear: 2000, maxYear: 2010 }));
	assert.deepEqual(labels(), ["1990", "05", "06"]);
});

test("a value that is not a number keeps the placeholder", () => {
	render(jsx(TimePicker, { value: "10:xx" }));
	assert.deepEqual(labels(), ["10", "mm"]);
});

test("only the chosen option of the list is checked", async () => {
	render(jsx(TimePicker, { value: "10:15", minuteStep: 15 }));
	host.emit(triggers()[1].id, "click", { x: 0, y: 0 });
	await measured();

	const list = host.root!.children[1].children[1].children[0];

	assert.deepEqual(
		list.children.map((row) => String(row.props.class).includes("ruvo-checked")),
		[false, true, false, false],
	);
});
