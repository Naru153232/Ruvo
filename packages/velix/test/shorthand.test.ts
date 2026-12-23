// 簡略化した属性(仕様書14章)が style と同じ形へ変わることを検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render } = await import("velix");
const { jsx } = await import("velix/jsx-runtime");

test("shorthand props become inline style", () => {
	render(jsx("view", { center: true, gap: 16, padding: "8px 4px" }));
	assert.equal(
		host.dump(),
		"<view style=justify-content: center; align-items: center; text-align: center; " +
			"gap: 16px; padding: 8px 4px></view>",
	);
});

test("size and weight set the font", () => {
	render(jsx("text", { size: 32, weight: "semibold" }));
	assert.equal(host.dump(), "<text style=font-size: 32px; font-weight: 600></text>");
});

test("style wins over shorthand props because it is written later", () => {
	render(jsx("view", { gap: 16, style: { gap: 4 } }));
	assert.equal(host.dump(), "<view style=gap: 16px; gap: 4px></view>");
	render(jsx("view", { gap: 16, style: "gap: 4px" }));
	assert.equal(host.dump(), "<view style=gap: 16px; gap: 4px></view>");
});

test("changing or removing a shorthand prop updates style", () => {
	render(jsx("view", { gap: 16 }));
	host.batches.length = 0;
	render(jsx("view", { gap: 16 }));
	assert.deepEqual(host.batches, []);
	render(jsx("view", { gap: 0, center: false }));
	assert.equal(host.dump(), "<view style=gap: 0></view>");
	render(jsx("view", {}));
	assert.equal(host.dump(), "<view></view>");
});
