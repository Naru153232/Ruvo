// レイアウト部品が View と既定のクラスに変わることを検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render, Row, Column, Container, Divider, SafeAreaView, ScrollView, Spacer, Text } =
	await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

test("each component is a view with its own class", () => {
	for (const [component, name] of [
		[Row, "ruvo-row"],
		[Column, "ruvo-column"],
		[Container, "ruvo-container"],
		[ScrollView, "ruvo-scroll-view"],
	] as const) {
		render(jsx(component, { children: jsx(Text, { children: "a" }) }));
		assert.equal(host.dump(), `<view class=${name}><text>"a"</text></view>`);
	}
});

test("the app's classes, props and events stay", () => {
	let pressed = 0;

	render(jsx(Row, { className: "bar", gap: 8, onPress: () => pressed++ }));
	assert.equal(host.dump(), "<view class=ruvo-row bar style=gap: 8px></view>");
	host.emit(host.root!.id, "click");
	assert.equal(pressed, 1);
	render(jsx(Row, { class: "bar" }));
	assert.equal(host.dump(), "<view class=ruvo-row bar></view>");
});

test("horizontal ScrollView, Spacer and Divider", () => {
	render(jsx(ScrollView, { horizontal: true }));
	assert.equal(host.dump(), "<view class=ruvo-scroll-view ruvo-horizontal></view>");
	render(jsx(Spacer, {}));
	assert.equal(host.dump(), "<view aria-hidden=true class=ruvo-spacer></view>");
	render(jsx(Divider, {}));
	assert.equal(host.dump(), "<view aria-hidden=true class=ruvo-divider></view>");
});

test("SafeAreaView avoids all edges unless told otherwise", () => {
	render(jsx(SafeAreaView, {}));
	assert.equal(
		host.dump(),
		"<view class=ruvo-safe-area ruvo-safe-top ruvo-safe-right " +
			"ruvo-safe-bottom ruvo-safe-left></view>",
	);

	render(jsx(SafeAreaView, { edges: ["bottom"] }));
	assert.equal(host.dump(), "<view class=ruvo-safe-area ruvo-safe-bottom></view>");
});

test("ScrollView wraps content only when asked", () => {
	render(jsx(ScrollView, { contentContainerStyle: "gap: 4px", children: jsx(Text, { children: "a" }) }));
	assert.equal(
		host.dump(),
		"<view class=ruvo-scroll-view><view class=ruvo-scroll-content style=gap: 4px>" +
			"<text>\"a\"</text></view></view>",
	);

	render(jsx(ScrollView, { stickyHeaderIndices: [0], children: [jsx(Text, { children: "a" })] }));
	assert.equal(
		host.dump(),
		"<view class=ruvo-scroll-view><view class=ruvo-sticky-header><text>\"a\"</text></view></view>",
	);
});

test("layout props become styles before the app's style", () => {
	render(jsx(Row, { align: "end", justify: "between", style: "color: red" }));
	assert.match(host.dump(), /style=align-items: flex-end; justify-content: space-between; color: red/);

	render(jsx(Divider, { thickness: 2 }));
	assert.match(host.dump(), /--ruvo-divider-thickness: 2px/);
});
