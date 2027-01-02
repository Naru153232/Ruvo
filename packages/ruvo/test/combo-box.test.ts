// ComboBox のガラス、内部の装飾、長い候補、親のスクロールを確認する。
import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";
import type { MockNode } from "./mock-host.ts";
import type { ComboBoxProps } from "ruvo";

const host = installMockHost();
const { BottomTabs, render, ComboBox, ScrollView, VirtualList } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const engine = (globalThis as any).__ruvo;
const commit = engine.commit.bind(engine);
const calls: unknown[][] = [];
let version = 0;

/** 位置の問い合わせとスクロール先を記録する。 */
engine.commit = (ops: any[][]) => {
	calls.push(...ops.filter((op) => op[0] === "command"));
	commit(ops.filter((op) => op[0] !== "command"));
};

/** 画面の更新を待つ。 */
async function tick(ms = 0): Promise<void> {
	await new Promise((resolve) => setTimeout(resolve, ms));
}

/** クラス名の一致する要素だけを取り出す。 */
function all(name: string, node: MockNode | null = host.root): MockNode[] {
	if (!node) {
		return [];
	}

	const own = String(node.props.class ?? "").split(" ").includes(name) ? [node] : [];

	return [...own, ...node.children.flatMap((child) => all(name, child))];
}

/** 対応する OS の部品がある場合も再現できるようにする。 */
function show(props: Partial<ComboBoxProps> = {}, native = false): MockNode {
	calls.length = 0;
	engine.hostInfo = native ? { controls: { combo: { width: 200, height: 30, options: [] } } } : undefined;
	host.emit(0, "viewport", { width: 400, height: 800, keyboardHeight: 0 });
	render(jsx(ScrollView, {
		children: jsx(ComboBox, { value: "", options: ["Tokyo", "Toronto", "Osaka"], ...props }),
	}, ++version));
	return all("ruvo-combo-input")[0];
}

/** 欄の画面内での位置を返す。 */
async function measured(y = 100, width = 240): Promise<void> {
	const slots = calls.splice(0).filter((call) => call[2] === "measure");

	assert.ok(slots.length);
	for (const [, id, , token] of slots) {
		host.emit(id as number, "measured", { token, x: 20, y, width, height: 44, pageX: 20, pageY: y });
	}
	await tick();
}

test("glass is shared by the field and the list and leaves the legacy control available", async () => {
	const input = show({ value: "Tokyo" }, true);

	assert.equal(all("ruvo-combo")[0].props["data-control"], undefined);
	assert.equal(all("ruvo-combo-field")[0].props["data-glass"], "regular");
	host.emit(input.id, "focus");
	await measured();
	assert.equal(all("ruvo-combo-list")[0].props["data-glass"], "regular");
	assert.equal(all("ruvo-combo-mark").length, 1);
	assert.equal(all("ruvo-combo-selected")[0].props["aria-selected"], true);

	for (const props of [{ native: true }, { glass: false }]) {
		show(props, true);
		const control = JSON.parse(String(all("ruvo-combo")[0].props["data-control"]));

		assert.equal(control.kind, "combo");
		assert.deepEqual(control.items, ["Tokyo", "Toronto", "Osaka"]);
		assert.equal(all("ruvo-glass").length, 0);
	}

	show({ native: false, glass: false }, true);
	assert.equal(all("ruvo-combo")[0].props["data-control"], undefined);
	assert.equal(all("ruvo-glass").length, 0);
	assert.equal(all("ruvo-combo-toggle").length, 0);
});

test("field, indicator, menu, selection and active option are independently styled", async () => {
	const tint = "rgba(130, 80, 230, 0.2)";
	const input = show({
		value: "Tokyo", glass: "clear", tint,
		classNames: {
			field: "box", input: "edit", toggle: "toggle", indicator: "arrow", list: "choices",
			option: "row", selectedOption: "current", activeOption: "focus", label: "title", mark: "check",
		},
		styles: {
			field: { borderRadius: 18 }, indicator: { color: "green" }, option: { padding: 12 },
			selectedOption: { fontWeight: 600 },
			activeOption: { color: "blue" }, label: { fontSize: 20 },
		},
	});

	host.emit(all("toggle")[0].id, "click", { x: 0, y: 0 });
	assert.ok(calls.some((op) => op[1] === input.id && op[2] === "focus"));
	await measured();
	assert.equal(all("choices")[0].props["data-glass"], "clear");
	assert.equal(all("box")[0].props["data-tint"], tint);
	assert.equal(all("choices")[0].props["data-tint"], tint);
	assert.match(String(all("box")[0].props.style), /border-radius: 18px/);
	assert.equal(all("arrow").length, 1);
	assert.match(String(all("ruvo-combo-arrow")[0].props.style), /color: green/);
	assert.equal(all("check").length, 1);
	assert.equal(all("row").length, 3);
	assert.equal(all("edit")[0].id, input.id);
	assert.match(String(all("current")[0].props.style), /font-weight: 600/);
	assert.match(String(all("title")[0].props.style), /font-size: 20px/);
	host.emit(input.id, "keydown", { key: "ArrowUp" });
	await tick();
	assert.match(String(all("focus")[0].props.style), /padding: 12px.*color: blue/);
	assert.equal(all("focus")[0], all("row")[2]);
	host.emit(all("toggle")[0].id, "click", { x: 0, y: 0 });
	await tick();
	assert.equal(all("choices").length, 0);
});

test("custom contents keep the input, row selection and active state", async () => {
	const values: string[] = [];
	const input = show({
		native: true, value: "Tokyo", onChange: (value) => values.push(value),
		renderIndicator: (open) => jsx("text", { children: open ? "close" : "open" }),
		renderOption: (name, row) => jsx("text", {
			children: [row.index, row.selected ? "!" : "", row.active ? ">" : "", name].join(""),
		}),
	}, true);

	assert.equal(all("ruvo-combo")[0].props["data-control"], undefined);
	assert.match(host.dump(), /"open"/);
	host.emit(input.id, "focus");
	await measured();
	host.emit(input.id, "keydown", { key: "ArrowUp" });
	await tick();
	assert.match(host.dump(), /"close"/);
	assert.match(host.dump(), /0!Tokyo/);
	assert.match(host.dump(), /2>Osaka/);
	assert.equal(all("ruvo-combo-option")[1].props["aria-label"], "Toronto");
	host.emit(all("ruvo-combo-option")[1].id, "click", { x: 0, y: 0 });
	await tick();
	assert.deepEqual(values, ["Toronto"]);
	assert.equal(all("ruvo-combo-list").length, 0);
	host.emit(input.id, "input", { value: "free" });
	assert.deepEqual(values, ["Toronto", "free"]);
});

test("a long list renders only nearby options and scrolls to the last with ArrowUp", async () => {
	const options = Array.from({ length: 5000 }, (_, index) => "City" + index);
	const values: string[] = [];
	let rows = 0;
	const input = show({
		options, onChange: (value) => values.push(value),
		renderOption: (name) => {
			rows++;
			return jsx("text", { children: name });
		},
	});

	assert.equal(rows, 0);
	host.emit(input.id, "focus");
	await measured();
	assert.ok(rows >= 6 && rows < 20, String(rows));
	host.emit(input.id, "keydown", { key: "ArrowUp" });
	await tick();
	const scroll = all("ruvo-virtual-list")[0];
	const target = calls.find((op) => op[1] === scroll.id && op[2] === "scrollTo");

	assert.ok(target && Number(target[4]) > 219000 && target[5] === false);
	host.emit(scroll.id, "scroll", { left: 0, top: 5000 * 44 - 264 });
	await tick();
	assert.match(host.dump(all("ruvo-combo-active")[0]), /City4999/);
	assert.ok(all("ruvo-combo-option").length < 20);
	host.emit(input.id, "keydown", { key: "Enter" });
	await tick();
	assert.deepEqual(values, ["City4999"]);
});

test("the list follows its parent but ignores its own scroll and stays above the keyboard", async () => {
	const input = show({ options: Array.from({ length: 60 }, (_, i) => String(i)) });

	host.emit(input.id, "focus");
	await measured(225);
	const panel = () => String(all("ruvo-combo-list")[0].props.style);
	const parent = all("ruvo-scroll-view")[0];

	assert.match(panel(), /top: 277px/);
	host.emit(parent.id, "scroll", { left: 0, top: 40 });
	await tick();
	assert.match(panel(), /top: 237px/);
	host.emit(all("ruvo-virtual-list")[0].id, "scroll", { left: 0, top: 176 });
	await tick();
	assert.match(panel(), /top: 237px/);
	assert.ok(!calls.some((op) => op[2] === "measure"));
	host.emit(0, "viewport", { width: 400, height: 800, keyboardHeight: 400 });
	await tick();
	await measured(220);
	assert.match(panel(), /bottom: 588px/);
	host.emit(parent.id, "scroll", { left: 0, top: 400 });
	await tick();
	assert.equal(all("ruvo-combo-list").length, 0);
	host.emit(parent.id, "scroll", { left: 0, top: 40 });
	await tick();
	assert.match(panel(), /bottom: 588px/);
});

test("入れ子の横スクロールと仮想一覧のどちらにも候補が追従する", async () => {
	calls.length = 0;
	engine.hostInfo = { name: "windows" };
	host.emit(0, "viewport", { width: 400, height: 800, keyboardHeight: 0 });
	render(jsx(ScrollView, {
		class: "outer", horizontal: true,
		children: jsx(VirtualList<number>, {
			class: "inner", itemSize: 50, height: 180,
			data: Array.from({ length: 30 }, (_, i) => i),
			renderItem: (index: number) => index === 0
				? jsx(ComboBox, { value: "", options: ["Tokyo", "Nagoya"] })
				: String(index),
		}),
	}, ++version));
	const input = all("ruvo-combo-input")[0];
	const outer = all("outer")[0];
	const inner = all("inner")[0];

	host.emit(input.id, "focus");
	await measured(190);
	host.emit(outer.id, "scroll", { left: 10, top: 0 });
	host.emit(inner.id, "scroll", { left: 0, top: 25 });
	await tick();
	const panel = all("ruvo-combo-list")[0];

	assert.match(String(panel.props.style), /left: 10px/);
	assert.match(String(panel.props.style), /top: 217px/);
	host.emit(outer.id, "scroll", { left: 280, top: 0 });
	await tick();
	assert.equal(all("ruvo-combo-list").length, 0);
	host.emit(outer.id, "scroll", { left: 0, top: 0 });
	await tick();
	assert.match(String(all("ruvo-combo-list")[0].props.style), /left: 20px/);
	assert.ok(!calls.some((op) => op[2] === "measure"));
});

test("a pending measurement is discarded after blur and pressing a row keeps the list open", async () => {
	const input = show();

	host.emit(input.id, "focus");
	host.emit(input.id, "blur");
	await tick(240);
	await measured();
	assert.equal(all("ruvo-combo-list").length, 0);
	host.emit(input.id, "focus");
	await measured();

	const list = all("ruvo-combo-list")[0];

	host.emit(list.id, "pointerdown", { pointerId: 3, x: 0, y: 0 });
	host.emit(input.id, "blur");
	await tick(240);
	assert.equal(all("ruvo-combo-list").length, 1);
	host.emit(list.id, "pointercancel", { pointerId: 3, x: 0, y: 0 });
	await tick(240);
	assert.equal(all("ruvo-combo-list").length, 0);
});

test("Windows の広い入力欄に幅を合わせ、候補を回してもタブを縮めたり閉じたりしない", async () => {
	engine.hostInfo = { name: "windows" };
	host.emit(0, "viewport", { width: 900, height: 600, keyboardHeight: 0 });
	render(jsx(BottomTabs, {
		value: "home", items: [{ value: "home", label: "家" }],
		minimizeBehavior: "onScrollDown", minimizeStyle: "hide",
		children: jsx(ComboBox, {
			value: "", options: Array.from({ length: 100 }, (_, index) => String(index)),
		}),
	}));
	const input = all("ruvo-combo-input")[0];

	host.emit(input.id, "focus");
	await measured(100, 480);
	assert.match(String(all("ruvo-combo-list")[0].props.style), /min-width: 480px/);
	const scroller = all("ruvo-virtual-list")[0];

	host.emit(input.id, "blur");
	await tick(120);
	host.emit(scroller.id, "scroll", { left: 0, top: 132 });
	await tick(115);
	assert.equal(all("ruvo-bottom-bar").length, 1);
	assert.equal(all("ruvo-combo-list").length, 1);
	host.emit(all("ruvo-combo-option")[0].id, "click", { x: 0, y: 0 });
	assert.equal(all("ruvo-combo-list").length, 0);
});

test("focus and click share a measurement and Escape cancels a pending open", async () => {
	const input = show();

	host.emit(input.id, "focus");
	host.emit(input.id, "click", { x: 0, y: 0 });
	assert.equal(calls.filter((op) => op[2] === "measure").length, 1);
	host.emit(input.id, "keydown", { key: "Escape" });
	await measured();
	assert.equal(all("ruvo-combo-list").length, 0);
	host.emit(input.id, "click", { x: 0, y: 0 });
	await measured();
	assert.equal(all("ruvo-combo-list").length, 1);
});
