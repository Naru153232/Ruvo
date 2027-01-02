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

test("SystemButton は削除の色と種類を OS に渡し、無効なときは押下を無視する", () => {
	const controls = { "button:bordered": support(["tint"]) };
	let pressed = 0;
	const props = {
		title: "消す", variant: "bordered", destructive: true, onPress: () => pressed++,
	};

	for (const disabled of [false, true]) {
		show(jsx(SystemButton, { ...props, disabled }), controls);

		const [button] = all("ruvo-system-bordered");

		assert.ok(all("ruvo-system-destructive").includes(button));
		assert.deepEqual(spec(button), {
			kind: "button", variant: "bordered", items: ["消す"], tint: "#dc2626", disabled,
		});
		host.emit(button.id, "control", { phase: "change", value: 1 });
		assert.equal(pressed, 1);
	}
});

test("Popover points its arrow at the anchor on any side, also on glass", async () => {
	host.emit(0, "viewport", { width: 400, height: 800 });
	show(jsx(Popover, { visible: true, placement: "right", content: "x" }));
	await measured(20, 100, 40, 40);

	const [panel] = all("ruvo-popover");

	assert.match(String(panel.props.style), /left: 68px/);
	assert.match(String(all("ruvo-popover-arrow")[0].props.style), /left: 60px; top: 112px/);
	show(jsx(Popover, { visible: true, glass: true, content: "x" }));
	await measured(20, 100, 40, 40);
	assert.equal(all("ruvo-popover")[0].props["data-glass"], "regular");

	const [tip] = all("ruvo-popover-arrow");

	// しっぽは面と同じ塗りにするが、OS の面は増やさない。
	assert.ok(all("ruvo-glass").includes(tip));
	assert.equal(tip.props["data-glass"], undefined);
	assert.doesNotMatch(String(tip.props.style), /currentColor/);

	for (const [placement, side] of [
		["top", "top"], ["bottom", "bottom"], ["left", "left"], ["right", "right"],
	] as const) {
		show(jsx(Popover, { visible: true, placement, content: "x" }));
		await measured(180, 380, 40, 40);

		const [arrow] = all("ruvo-popover-arrow");

		assert.ok(all(`ruvo-tip-${side}`).includes(arrow), placement);
		assert.match(String(arrow.props.style), /clip-path: polygon/);
		assert.match(String(arrow.props.style), /currentColor/);
	}

	// 画面の端の小さな起点でも、しっぽは起点から外れない。
	show(jsx(Popover, { visible: true, placement: "bottom", content: "x" }));
	await measured(8, 100, 16, 16);
	assert.match(String(all("ruvo-popover-arrow")[0].props.style), /left: 16px/);
});

test("Popover は iOS だけ既定でガラスになり、通常の面と矢印に戻せる", async (t) => {
	const saved = engine.hostInfo;
	const props = { visible: true, content: "中身", panelClass: "custom-panel" };

	t.after(() => {
		engine.hostInfo = saved;
	});
	host.emit(0, "viewport", { width: 400, height: 800 });

	for (const name of ["ios", "macos", "android", "web", "linux", "windows"]) {
		engine.hostInfo = { name };
		render(jsx(Popover, props, name));
		await measured(20, 100, 40, 40);

		const [panel] = all("ruvo-popover");
		const glass = name === "ios";

		assert.equal(panel.props["data-glass"], glass ? "regular" : undefined, name);
		// ガラスは面としっぽの 2 つに付く。
		assert.equal(all("ruvo-glass").length, glass ? 2 : 0, name);
		assert.equal(all("ruvo-popover-arrow").length, 1, name);
		assert.equal(panel.props.role, "dialog");
		assert.ok(all("custom-panel").includes(panel));
	}

	engine.hostInfo = { name: "ios" };
	render(jsx(Popover, { ...props, glass: "clear" }));
	await measured(20, 100, 40, 40);

	const [panel] = all("ruvo-popover");

	assert.ok(all("ruvo-glass-clear").includes(panel));

	assert.equal(panel.props["data-glass"], "clear");
	render(jsx(Popover, { ...props, glass: false }));
	assert.equal(all("ruvo-popover")[0].id, panel.id);
	assert.equal(panel.props["data-glass"], undefined);
	assert.equal(all("ruvo-glass").length, 0);
	assert.equal(all("ruvo-popover-arrow").length, 1);
	render(jsx(Popover, { ...props, glass: false, arrow: false }));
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

const { PanResponder, SearchBar, Slider, useState } = await import("ruvo");

/** 描き直しを待つ。 */
const tick = (ms = 0): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

/** 後から `disabled` を切り替えられるように描き、切り替える関数を返す。 */
function disabling(
	make: (disabled: boolean) => unknown, controls?: Record<string, object>,
): (disabled: boolean) => Promise<void> {
	let set: (disabled: boolean) => void = () => {};
	const Toggle = () => {
		const [disabled, change] = useState(false);

		set = change;

		return make(disabled) as any;
	};

	show(jsx(Toggle, {}), controls);

	return async (disabled) => {
		set(disabled);
		await tick();
	};
}

const OPTIONS = [{ value: "a", label: "A" }, { value: "b", label: "B" }];

test("a horizontal drag on a Slider is not taken by an outer swipe", async () => {
	let grants = 0;
	const pan = PanResponder.create({
		onMoveShouldSetPanResponderCapture: () => true,
		onPanResponderGrant: () => grants++,
	});
	const values: number[] = [];

	show(jsx(View, {
		...pan.panHandlers,
		children: jsx(Slider, { value: 50, onChange: (value: number) => values.push(value) }),
	}));

	const [slider] = all("ruvo-slider");
	const at = (x: number, y: number) =>
		({ pointerId: 7, pointerType: "touch", x, y, offsetX: x, offsetY: y, width: 100, height: 24 });

	host.emit(slider.id, "pointerdown", at(50, 10));
	await tick();
	host.emit(slider.id, "pointermove", at(80, 12));
	await tick();
	// 横に引き始めた後は、縦へずれても譲らない。
	host.emit(slider.id, "pointermove", at(82, 90));
	host.emit(slider.id, "pointerup", at(82, 90));
	assert.equal(grants, 0);
	assert.deepEqual(values, [80, 82]);

	// 縦に引き始めた指は、外側の部品に譲る。
	host.emit(slider.id, "pointerdown", at(50, 10));
	await tick();
	host.emit(slider.id, "pointermove", at(52, 40));
	host.emit(slider.id, "pointerup", at(52, 40));
	assert.equal(grants, 1);
});

test("a Slider disabled during a drag completes the drag once", async () => {
	const done: number[] = [];
	const disable = disabling((disabled) =>
		jsx(Slider, { value: 30, disabled, onSlidingComplete: (value: number) => done.push(value) }));
	const [slider] = all("ruvo-slider");

	host.emit(slider.id, "pointerdown", { pointerId: 8, x: 0, y: 0, offsetX: 40, width: 100 });
	await tick();
	await disable(true);
	host.emit(slider.id, "pointercancel", { pointerId: 8, x: 0, y: 0 });
	assert.deepEqual(done, [40]);
});

test("opened lists stay closed after the control is disabled and enabled again", async () => {
	const closed: string[] = [];
	const cases: [string, string, (disabled: boolean) => unknown][] = [
		["ruvo-select-trigger", "ruvo-select-list", (disabled) =>
			jsx(Select, { options: OPTIONS, disabled, onClose: () => closed.push("select") })],
		["ruvo-color-well", "ruvo-color-panel", (disabled) =>
			jsx(ColorPicker, { value: "#112233", disabled })],
		["ruvo-select-trigger", "ruvo-calendar", (disabled) =>
			jsx(DatePicker, { display: "compact", disabled })],
		["ruvo-combo-input", "ruvo-combo-option", (disabled) =>
			jsx(ComboBox, { value: "", options: ["x"], disabled })],
	];

	for (const [trigger, panel, make] of cases) {
		const disable = disabling(make);

		host.emit(all(trigger)[0].id, "click", { x: 0, y: 0 });
		await measured(10, 10, 100, 40);
		assert.notEqual(all(panel).length, 0, panel);
		await disable(true);
		await tick(200);
		await disable(false);
		await measured(10, 10, 100, 40);
		assert.equal(all(panel).length, 0, panel);
	}

	assert.deepEqual(closed, ["select"]);
});

test("ColorPicker sliders return to the color when the app keeps it", async () => {
	show(jsx(ColorPicker, { value: "#ff0000" }));
	host.emit(all("ruvo-color-well")[0].id, "click", { x: 0, y: 0 });
	await measured(10, 10, 30, 30);

	const lightness = () => all("ruvo-color-slider")[2];
	const at = { pointerId: 9, x: 0, y: 0, offsetX: 90, width: 100 };

	host.emit(lightness().id, "pointerdown", at);
	await tick();
	host.emit(lightness().id, "pointerup", at);
	await tick(10);
	assert.equal(lightness().props["aria-valuenow"], 50);
});

test("ComboBox closes with the back operation and after a press that picks nothing", async () => {
	show(jsx(ComboBox, { value: "", options: ["x", "y"] }));

	const [input] = all("ruvo-combo-input");

	host.emit(input.id, "focus", {});
	await measured(10, 10, 100, 40);
	host.emit(input.id, "keydown", { key: "GoBack" });
	await tick();
	assert.equal(all("ruvo-combo-option").length, 0);

	// マウスでは、候補の一覧を押すと欄を離れてから、一覧に押し始めが届く。
	host.emit(input.id, "focus", {});
	await measured(10, 10, 100, 40);

	const [list] = all("ruvo-combo-list");

	host.emit(input.id, "blur", {});
	host.emit(list.id, "pointerdown", { pointerId: 10, x: 0, y: 0 });
	host.emit(list.id, "pointerup", { pointerId: 10, x: 0, y: 0 });
	await tick(260);
	assert.equal(all("ruvo-combo-option").length, 0);
});

test("the clear button of SearchBar keeps the input focused", () => {
	const values: string[] = [];

	show(jsx(SearchBar, { value: "abc", onChange: (value: string) => values.push(value) }));
	calls = [];
	host.emit(all("ruvo-chip-remove")[0].id, "click", { x: 0, y: 0 });
	assert.deepEqual(values, [""]);
	assert.deepEqual(calls, [["command", all("ruvo-search-input")[0].id, "focus"]]);
});

test("WheelPicker reports the settled row to the newest onChange", async () => {
	const chosen: string[] = [];
	let rename: (name: string) => void = () => {};
	const Wheel = () => {
		const [name, set] = useState("old");

		rename = set;

		return jsx(WheelPicker, {
			options: ["a", "b"], value: "a", onChange: (value: string) => chosen.push(`${name} ${value}`),
		});
	};

	show(jsx(Wheel, {}));
	host.emit(all("ruvo-wheel-list")[0].id, "scroll", { left: 0, top: 32 });
	rename("new");
	await tick(250);
	assert.deepEqual(chosen, ["new b"]);
});

test("DatePicker with native={false} draws its own lists", async () => {
	show(jsx(DatePicker, { native: false }));
	engine.hostInfo = { dialogs: { menu: true, date: true } };
	host.emit(all("ruvo-select-trigger")[0].id, "click", { x: 0, y: 0 });
	await measured(10, 10, 100, 40);
	assert.notEqual(all("ruvo-select-list").length, 0);
});
