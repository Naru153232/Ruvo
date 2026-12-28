// 部品の中の部分への指定が、対応する要素だけに足されることを検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";
import type { MockNode } from "./mock-host.ts";

const host = installMockHost();
const { render, Accordion, Progress, Slider } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

/** 指定したクラスを持つ要素を順に集める。 */
function all(name: string, node: MockNode | null = host.root): MockNode[] {
	if (!node) {
		return [];
	}

	const found = String(node.props.class ?? "").split(" ").includes(name) ? [node] : [];

	return [...found, ...node.children.flatMap((child) => all(name, child))];
}

test("classNames and styles reach the named part and go away with it", () => {
	const styles = { thumb: { width: 30 } };

	render(jsx(Slider, { value: 1, classNames: { track: "mine" }, styles }));
	assert.equal(all("ruvo-slider-track")[0]!.props.class, "ruvo-slider-track mine");
	assert.match(String(all("ruvo-slider-thumb")[0]!.props.style), /width: ?30px/);
	assert.equal(all("ruvo-slider")[0]!.props.classNames, undefined);

	render(jsx(Slider, { value: 1 }));
	assert.equal(all("ruvo-slider-track")[0]!.props.class, "ruvo-slider-track");
	assert.doesNotMatch(String(all("ruvo-slider-thumb")[0]!.props.style), /width: ?30px/);
});

test("parts of an outer component do not reach a nested one of the same kind", () => {
	const inner = jsx(Accordion, { title: "内側", open: true, children: "本文" });

	render(jsx(Accordion, { title: "外側", open: true, classNames: { header: "outer" }, children: inner }));

	const headers = all("ruvo-accordion-header").map((node) => node.props.class);

	assert.deepEqual(headers, ["ruvo-accordion-header outer", "ruvo-accordion-header"]);
});

test("an indeterminate circular Progress draws an arc on a ring", () => {
	render(jsx(Progress, { variant: "circular", indeterminate: true }));
	assert.equal(JSON.parse(String(all("ruvo-ring-canvas")[0]!.props.commands)).length, 2);
});
