// style の単位、並べ替え、Intl のない数値の書き方、Skeleton の style を確認する。
import assert from "node:assert/strict";
import { test } from "node:test";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render } = await import("velix");
const { jsx } = await import("velix/jsx-runtime");
const { styleText } = await import("velix/props");
const { Skeleton } = await import("velix/controls");
const { openDatabase } = await import("velix/database");
const { formatNumber } = await import("velix/format");

test("単位のない属性には px を付けない", () => {
	const names = [
		"gridColumn", "gridRow", "gridArea", "gridColumnStart", "gridColumnEnd",
		"gridRowStart", "gridRowEnd", "scale", "z-index", "line-height", "flex-grow",
		"fillOpacity", "stroke-opacity", "stopOpacity", "floodOpacity", "strokeMiterlimit",
	];

	for (const name of names) {
		assert.doesNotMatch(styleText({ [name]: 2 }), /px/, name);
	}

	assert.equal(styleText({ marginTop: 2 }), "margin-top: 2px");
});

test("降順でも値のない行は後ろに置く", async () => {
	const saved = new Map<string, string>();
	const files = {
		readText: async (path: string) => saved.get(path) ?? null,
		writeText: async (path: string, text: string) => void saved.set(path, text),
		list: async () => [...saved.keys()].map((name) => ({ name })),
		exists: async (path: string) => saved.has(path),
		remove: async (path: string) => void saved.delete(path),
	};
	const table = openDatabase("app", files as never).table<{ rank?: number }>("items");

	await table.put("none", {});
	await table.put("low", { rank: 1 });
	await table.put("high", { rank: 2 });

	const rows = await table.find({ orderBy: "rank", descending: true });

	assert.deepEqual(rows.map((row) => row.id), ["high", "low", "none"]);
});

test("Intl がなくても数値の指定に従う", () => {
	const intl = globalThis.Intl;

	Reflect.deleteProperty(globalThis, "Intl");

	try {
		assert.equal(formatNumber("en", -0.0001), "0");
		assert.equal(formatNumber("en", 1e21), "1,000,000,000,000,000,000,000");
		assert.equal(formatNumber("en", 0.25, { style: "percent" }), "25%");
		assert.equal(formatNumber("de", 0.25, { style: "percent" }), "25\u00a0%");
		assert.equal(formatNumber("en", 1234567, { useGrouping: false }), "1234567");
	} finally {
		globalThis.Intl = intl;
	}
});

test("Skeleton は文字列の style に大きさを足す", () => {
	render(jsx(Skeleton, { width: 40, height: 12, radius: 6, style: "opacity: 0.5" }));

	const style = String(host.root!.props.style);

	for (const part of ["width: 40px", "height: 12px", "border-radius: 6px", "opacity: 0.5"]) {
		assert.ok(style.includes(part), style);
	}
});
