// `style` オブジェクトが CSS の宣言へ正しく変わることを検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render } = await import("velix");
const { jsx } = await import("velix/jsx-runtime");

test("unitless numbers stay unitless", () => {
	render(jsx("view", { style: { aspectRatio: 1.5, animationIterationCount: 2, width: 3 } }));
	assert.equal(
		host.dump(),
		"<view style=aspect-ratio: 1.5; animation-iteration-count: 2; width: 3px></view>",
	);
});

test("custom properties keep their name and number", () => {
	render(jsx("view", { style: { "--Main": 3, "--gap-x": "4px" } }));
	assert.equal(host.dump(), "<view style=--Main: 3; --gap-x: 4px></view>");
});
