// 値を選ぶ、示す部品の、Ruvo の描画と OS の部品の切り替えを検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";
import type { MockNode } from "./mock-host.ts";

const host = installMockHost();
const {
	render, ColorPicker, ComboBox, DatePicker, DateTimePicker, Gauge, MultiDatePicker, Popover,
	Progress, Rating, Select, SystemButton, View, WheelPicker,
} = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

const engine = (globalThis as any).__ruvo;
const commit = engine.commit.bind(engine);
let calls: unknown[][] = [];

/** 要素への命令は取り出し、画面の変更だけを代役に渡す。 */
engine.commit = (ops: any[][]) => {
	calls.push(...ops.filter((op) => op[0] === "command"));
	commit(ops.filter((op) => op[0] !== "command"));
};

/** 要素の位置を調べる命令に答えて、描き直しを待つ。 */
async function measured(x: number, y: number, width: number, height: number): Promise<void> {
	for (const [, id, , token] of calls.splice(0).filter((call) => call[2] === "measure")) {
		host.emit(id as number, "measured", { token, x, y, width, height, pageX: x, pageY: y });
	}

	await new Promise((resolve) => setTimeout(resolve, 0));
}

/** クラスを持つ要素をすべて集める。 */
function all(name: string, node: MockNode | null = host.root): MockNode[] {
	if (!node) {
		return [];
	}

	const own = String(node.props.class ?? "").split(" ").includes(name) ? [node] : [];

	return [...own, ...node.children.flatMap((child) => all(name, child))];
}

/** ホストが持つ部品を差し替えて描く。 */
function show(element: unknown, controls?: Record<string, object>): void {
	engine.hostInfo = controls ? { controls } : undefined;
	render(jsx(View, { children: [element] }, String(Math.random())));
}

/** OS の部品を持つ代役。 */
const support = (options: string[] = []) => ({ width: 100, height: 30, options });

/** 要素の `data-control` を読む。 */
const spec = (node: MockNode) => JSON.parse(String(node.props["data-control"]));

test("the calendar picks a day inside the range and ignores the outside", () => {
	const chosen: string[] = [];

	show(jsx(DatePicker, {
		display: "graphical", value: "2026-02-10", minimumDate: "2026-02-05",
		onChange: (day: string) => chosen.push(day),
	}));

	const days = all("ruvo-calendar-day");

	assert.equal(days.length, 28);
	assert.equal(days[3].props.disabled, true);
	assert.equal(days[9].props["aria-pressed"], true);
	host.emit(days[11].id, "click", { x: 0, y: 0 });
	assert.deepEqual(chosen, ["2026-02-12"]);
});

test("arrow keys move the calendar into the next month", () => {
	show(jsx(DatePicker, { display: "graphical", value: "2026-02-28" }));
	host.emit(all("ruvo-calendar")[0].id, "keydown", { key: "ArrowRight" });
	assert.equal(all("ruvo-calendar-day").length, 31);
});

test("MultiDatePicker adds and removes days in order", () => {
	const chosen: string[][] = [];

	show(jsx(MultiDatePicker, {
		value: ["2026-02-10"], onChange: (days: string[]) => chosen.push(days),
	}));
	host.emit(all("ruvo-calendar-day")[1].id, "click", { x: 0, y: 0 });
	host.emit(all("ruvo-calendar-day")[9].id, "click", { x: 0, y: 0 });
	assert.deepEqual(chosen, [["2026-02-02", "2026-02-10"], []]);
});

test("the OS calendar receives the text value and returns a new one", () => {
	const chosen: string[][] = [];

	show(
		jsx(MultiDatePicker, {
			value: ["2026-02-10", "2026-02-11"], onChange: (days: string[]) => chosen.push(days),
		}),
		{ days: support() },
	);

	const [node] = all("ruvo-date");

	assert.equal(spec(node).text, "2026-02-10,2026-02-11");
	host.emit(node.id, "control", { phase: "change", text: "2026-03-01,2026-02-01" });
	assert.deepEqual(chosen, [["2026-02-01", "2026-03-01"]]);
});

test("DateTimePicker uses the native variant only when the host has it", () => {
	const controls = { "datetime:wheel": support() };

	show(jsx(DateTimePicker, { display: "wheel", value: "2026-02-10T08:05" }), controls);
	assert.equal(spec(all("ruvo-date")[0]).variant, "wheel");
	show(jsx(DateTimePicker, { display: "graphical", value: "2026-02-10T08:05" }), controls);
	assert.equal(all("ruvo-date")[0].props["data-control"], undefined);
	assert.equal(all("ruvo-wheel").length, 2);
});

test("ColorPicker asks for alpha support and drops it otherwise", () => {
	const chosen: string[] = [];
	const change = (value: string) => chosen.push(value);

	show(jsx(ColorPicker, { value: "#112233", alpha: true }), { color: support() });
	assert.equal(all("ruvo-color-well")[0].props["data-control"], undefined);
	show(jsx(ColorPicker, { value: "#112233", onChange: change }), { color: support() });

	const [well] = all("ruvo-color-well");

	host.emit(well.id, "control", { phase: "change", text: "#445566ff" });
	assert.deepEqual(chosen, ["#445566"]);
});

test("Select display menu becomes a native control only when asked", () => {
	const options = [{ value: "a", label: "A" }, { value: "b", label: "B" }];

	show(jsx(Select, { options, value: "a" }), { select: support() });
	assert.equal(all("ruvo-select-trigger")[0].props["data-control"], undefined);
	show(jsx(Select, { options, value: "b", display: "menu" }), { select: support() });
	assert.equal(spec(all("ruvo-select-trigger")[0]).value, 1);
});

test("Gauge clamps the value and picks the color of its stage", () => {
	show(jsx(Gauge, { value: 200, max: 100, color: ["#111111", "#222222"] }), {
		gauge: support(["tint"]),
	});
	assert.equal(host.root!.children[0].props["aria-valuenow"], 100);
	assert.match(String(all("ruvo-gauge-fill")[0].props.style), /100%.*#222222/);
	assert.equal(all("ruvo-gauge")[0].props["data-control"], undefined);
});

test("a circular Progress draws a ring", () => {
	show(jsx(Progress, { variant: "circular", value: 0.5 }));
	assert.equal(all("ruvo-ring-canvas").length, 1);
});

test("Rating picks half stars and stays read-only without onChange", () => {
	const chosen: number[] = [];

	show(jsx(Rating, { value: 1, allowHalf: true, onChange: (value: number) => chosen.push(value) }));

	const star = all("ruvo-rating-star")[2];

	host.emit(star.id, "pointerdown", { offsetX: 3, width: 24 });
	host.emit(star.id, "click", { x: 0, y: 0 });
	assert.deepEqual(chosen, [2.5]);
	show(jsx(Rating, { value: 3 }), { rating: support() });
	assert.equal(all("ruvo-rating")[0].props.role, "img");
	assert.equal(all("ruvo-rating")[0].props["data-control"], undefined);
});

test("ComboBox narrows the options and picks with the keyboard", async () => {
	const chosen: string[] = [];

	host.emit(0, "viewport", { width: 400, height: 800 });
	show(jsx(ComboBox, {
		value: "to", options: ["Tokyo", "Toronto", "Osaka"],
		onChange: (value: string) => chosen.push(value),
	}));

	const [input] = all("ruvo-combo-input");

	host.emit(input.id, "focus", {});
	await measured(10, 10, 200, 40);
	assert.equal(all("ruvo-combo-option").length, 2);
	host.emit(input.id, "keydown", { key: "ArrowDown" });
	await new Promise((resolve) => setTimeout(resolve, 0));
	host.emit(input.id, "keydown", { key: "Enter" });
	await new Promise((resolve) => setTimeout(resolve, 0));
	assert.deepEqual(chosen, ["Tokyo"]);
	assert.equal(all("ruvo-combo-option").length, 0);
});

test("SystemButton falls back when the host cannot tint it", () => {
	show(jsx(SystemButton, { title: "削除", destructive: true }), { button: support() });
	assert.equal(all("ruvo-system-button")[0].props["data-control"], undefined);
	show(jsx(SystemButton, { title: "保存" }), { button: support() });
	assert.deepEqual(spec(all("ruvo-system-button")[0]).items, ["保存"]);
});

test("Popover points its arrow at the anchor on any side, except on glass", async () => {
	host.emit(0, "viewport", { width: 400, height: 800 });
	show(jsx(Popover, { visible: true, placement: "right", content: "x" }));
	await measured(20, 100, 40, 40);

	const [panel] = all("ruvo-popover");

	assert.match(String(panel.props.style), /left: 68px/);
	assert.match(String(all("ruvo-popover-arrow")[0].props.style), /left: 60px; top: 112px/);
	show(jsx(Popover, { visible: true, glass: true, content: "x" }));
	await measured(20, 100, 40, 40);
	assert.equal(all("ruvo-popover")[0].props["data-glass"], "regular");
	assert.equal(all("ruvo-popover-arrow").length, 0);
});

test("WheelPicker picks the row where the scroll settles, and by arrow keys", async () => {
	const chosen: string[] = [];

	show(jsx(WheelPicker, {
		options: ["a", "b", "c"], value: "a", onChange: (value: string) => chosen.push(value),
	}));
	host.emit(all("ruvo-wheel")[0].id, "keydown", { key: "ArrowDown" });
	host.emit(all("ruvo-wheel-list")[0].id, "scroll", { left: 0, top: 66 });
	await new Promise((resolve) => setTimeout(resolve, 250));
	assert.deepEqual(chosen, ["b", "c"]);
});
