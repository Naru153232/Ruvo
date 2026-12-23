// レイアウト部品が View と既定のクラスに変わることを検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render, Row, Column, Container, Divider, SafeAreaView, ScrollView, Spacer, Text } =
	await import("velix");
const { jsx } = await import("velix/jsx-runtime");

test("each component is a view with its own class", () => {
	for (const [component, name] of [
		[Row, "velix-row"],
		[Column, "velix-column"],
		[Container, "velix-container"],
		[ScrollView, "velix-scroll-view"],
	] as const) {
		render(jsx(component, { children: jsx(Text, { children: "a" }) }));
		assert.equal(host.dump(), `<view class=${name}><text>"a"</text></view>`);
	}
});

test("the app's classes, props and events stay", () => {
	let pressed = 0;

	render(jsx(Row, { className: "bar", gap: 8, onPress: () => pressed++ }));
	assert.equal(host.dump(), "<view class=velix-row bar style=gap: 8px></view>");
	host.emit(host.root!.id, "click");
	assert.equal(pressed, 1);
	render(jsx(Row, { class: "bar" }));
	assert.equal(host.dump(), "<view class=velix-row bar></view>");
});

test("horizontal ScrollView, Spacer and Divider", () => {
	render(jsx(ScrollView, { horizontal: true }));
	assert.equal(host.dump(), "<view class=velix-scroll-view velix-horizontal></view>");
	render(jsx(Spacer, {}));
	assert.equal(host.dump(), "<view aria-hidden=true class=velix-spacer></view>");
	render(jsx(Divider, {}));
	assert.equal(host.dump(), "<view aria-hidden=true class=velix-divider></view>");
});

test("SafeAreaView avoids all edges unless told otherwise", () => {
	render(jsx(SafeAreaView, {}));
	assert.equal(
		host.dump(),
		"<view class=velix-safe-area velix-safe-top velix-safe-right " +
			"velix-safe-bottom velix-safe-left></view>",
	);

	render(jsx(SafeAreaView, { edges: ["bottom"] }));
	assert.equal(host.dump(), "<view class=velix-safe-area velix-safe-bottom></view>");
});
