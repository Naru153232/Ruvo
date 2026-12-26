// List、VirtualList、SectionList の見出し、区切り、列、区画を検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render, List, VirtualList, SectionList, Text } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

const text = (value: string) => jsx(Text, { children: value });

test("List takes data, a header, separators and columns", () => {
	render(jsx(List<string>, {
		data: ["a", "b", "c"],
		numColumns: 2,
		ListHeaderComponent: () => text("head"),
		ItemSeparatorComponent: text("-"),
		renderItem: text,
	}));

	const dump = host.dump();

	assert.match(dump, /head.*ruvo-list-columns.*"a".*"b".*"-".*"c"/);
	render(jsx(List<string>, { items: [], ListEmptyComponent: text("none"), renderItem: text }));
	assert.match(host.dump(), /none/);
});

test("VirtualList shows header, footer and a sticky row outside the window", () => {
	let list: any = null;

	render(jsx(VirtualList<string>, {
		data: Array.from({ length: 100 }, (_, index) => `row${index}`),
		itemSize: 50,
		height: 100,
		initialScrollIndex: 40,
		stickyHeaderIndices: [0],
		ListHeaderComponent: text("head"),
		ListFooterComponent: text("foot"),
		ref: (value: unknown) => (list = value),
		renderItem: text,
	}));

	const dump = host.dump();

	assert.match(dump, /head.*ruvo-sticky-header.*"row0".*"row40".*foot/);
	assert.doesNotMatch(dump, /"row20"/);
	assert.equal(typeof list.scrollToIndex, "function");
});

test("SectionList flattens sections with headers", () => {
	render(jsx(SectionList<string>, {
		sections: [{ title: "A", data: ["a1"] }, { title: "B", data: ["b1"] }],
		height: 500,
		renderSectionHeader: (section: { title?: string }) => text(section.title!),
		renderItem: text,
	}));

	assert.match(host.dump(), /"A".*"a1".*"B".*"b1"/);
});
