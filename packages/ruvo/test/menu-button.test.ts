// ボタンの位置に応じたメニューの配置と、OS のメニューとの使い分けを確かめる。
import assert from "node:assert/strict";
import { test } from "node:test";
import { installMockHost } from "./mock-host.ts";
import type { MockNode } from "./mock-host.ts";
import { dropdown } from "ruvo/menu-layout";

const host = installMockHost();
const engine = (globalThis as any).__ruvo;
const commit = engine.commit.bind(engine);
const calls: any[][] = [];

/** 要素の測定と OS へのメニューの依頼を記録する。 */
engine.commit = (ops: any[][]) => {
	const command = (op: any[]) => op[0] === "command" || op[0] === "dialog";

	calls.push(...ops.filter(command));
	commit(ops.filter((op) => !command(op)));
};

const { ContextMenu, MenuButton, Select, Toolbar, render } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { runtime } = await import("ruvo/runtime");
const { takeGesture } = await import("ruvo/operation");
const viewport = {
	width: 400, height: 800, safeArea: { left: 0, right: 0, top: 40, bottom: 24 }, keyboardHeight: 0,
};
const box = { x: 30, y: 360, width: 96, height: 44 };

/** クラス名で探す。 */
function find(name: string): MockNode {
	return host.find((node) => String(node.props.class ?? "").split(" ").includes(name));
}

/** 前の更新に続く処理を待つ。 */
const next = () => new Promise((resolve) => setTimeout(resolve, 0));

/** ボタンの位置を答えて、メニューの描画を待つ。 */
async function measure(at: typeof box): Promise<void> {
	const [command] = calls.splice(0);

	assert.equal(command?.[2], "measure");
	host.emit(command[1], "measured", { token: command[3], ...at, pageX: at.x, pageY: at.y });
	await next();
}

test("項目が収まれば下、長い一覧は広い側を使い、指したボタンを隠さない", () => {
	const at = { ...box, x: 300, y: 520 };
	const below = dropdown(at, viewport, 2, false);
	const above = dropdown(at, viewport, 12, true);

	assert.equal(below.top, "572px");
	assert.equal(below.right, "8px");
	assert.equal(below["max-height"], "196px");
	assert.equal(above.bottom, "288px");
	assert.equal(above["max-height"], "464px");
	assert.equal(dropdown(at, viewport, 12, true, "bottom").top, "572px");
	assert.equal(dropdown(at, viewport, 1, false, "right").right, "108px");
	assert.equal(dropdown({ ...box, y: 48 }, viewport, 1, false, "top").top, "100px");
});

test("キーボード、横の切り欠き、狭い画面を避ける", () => {
	const safeArea = { ...viewport.safeArea, left: 48, right: 32 };
	const view = { ...viewport, safeArea, keyboardHeight: 360 };
	const above = dropdown(box, view, 1, false);
	const side = dropdown({ ...box, y: 80, height: 336 }, view, 2, false);
	const tiny = dropdown(box, { ...view, width: 200 }, 1, false);

	assert.equal(above.bottom, "448px");
	assert.equal(above.left, "56px");
	assert.equal(side.left, "134px");
	assert.equal(side["max-width"], "226px");
	assert.equal(tiny["min-width"], "104px");
	assert.equal(tiny["max-width"], "104px");
});

test("iOS のドロップダウンは回転時に再測定し、閉じた後の応答は無視する", async () => {
	engine.hostInfo = { name: "ios", dialogs: { menu: true } };
	host.emit(0, "viewport", viewport);
	const events: string[] = [];

	render(jsx(ContextMenu, {
		mode: "dropdown", items: [{ label: "変更", onPress: () => events.push("選択") }],
		onOpen: () => events.push("開く"), onClose: () => events.push("閉じる"),
		children: jsx("button", { children: "操作" }),
	}));
	host.emit(host.find((node) => node.tag === "button").id, "click");
	await measure(box);
	assert.match(String(find("ruvo-menu-panel").props.style), /top: 412px/);
	host.emit(0, "viewport", { width: 800, height: 400 });
	await next();
	await measure({ ...box, y: 300 });
	assert.match(String(find("ruvo-menu-panel").props.style), /bottom: 108px/);
	host.emit(0, "viewport", viewport);
	await next();
	host.emit(find("ruvo-menu-item").id, "click");
	await measure(box);
	assert.equal(find("ruvo-menu-anchor").props["aria-expanded"], false);
	assert.deepEqual(events, ["開く", "閉じる", "選択"]);
	render(null);
});

test("ドロップダウンと Select は、重ねた押下でも一度だけ開いて閉じる", async () => {
	engine.hostInfo = { name: "web" };
	host.emit(0, "viewport", viewport);

	for (const name of ["ContextMenu", "Select"]) {
		const events: string[] = [];
		const onOpen = () => events.push("開く");
		const onClose = () => events.push("閉じる");

		render(name === "Select" ? jsx(Select, {
			options: [{ value: "a", label: "A" }], onOpen, onClose,
			onChange: () => events.push("選択"),
		}) : jsx(ContextMenu, {
			mode: "dropdown", items: [{ label: "A", onPress: () => events.push("選択") }],
			onOpen, onClose, children: jsx("button", { children: "操作" }),
		}));

		const button = host.find((node) => node.tag === "button").id;

		calls.length = 0;
		host.emit(button, "click");
		host.emit(button, "click");

		// 古い測定の応答では開かず、最後の応答だけで開く。
		const [old, last] = calls.splice(0);

		host.emit(old[1], "measured", { token: old[3], ...box, pageX: box.x, pageY: box.y });
		await next();
		assert.deepEqual(events, []);
		host.emit(last[1], "measured", { token: last[3], ...box, pageX: box.x, pageY: box.y });
		await next();

		const row = find(name === "Select" ? "ruvo-select-option" : "ruvo-menu-item").id;

		host.emit(row, "click");
		host.emit(row, "click");
		assert.deepEqual(events, ["開く", "閉じる", "選択"], name);
		render(null);
	}
});

test("iOS の MenuButton は既定で、ドロップダウンは明示したときに OS に枠を渡す", async () => {
	engine.hostInfo = { name: "ios", dialogs: { menu: true } };
	const items = [
		{ label: "変更", onPress: () => {}, icon: "ruvo-asset:edit.svg", checked: true },
		{ label: "削除", onPress: () => {}, disabled: true, destructive: true, separatorBefore: true },
	];

	for (const element of [
		jsx(MenuButton, { items, children: "操作" }),
		jsx(ContextMenu, {
			mode: "dropdown", native: true, items, children: jsx("button", { children: "操作" }),
		}),
	]) {
		render(element);
		host.emit(host.find((node) => node.tag === "button").id, "click");
		await measure(box);

		const [opened] = calls.splice(0);

		assert.equal(opened[0], "dialog");
		assert.deepEqual(opened[2].anchor, [30, 360, 96, 44]);
		assert.equal(opened[2].buttons[0].icon, "ruvo-asset:edit.svg");
		assert.equal(opened[2].buttons[0].checked, true);
		assert.equal(opened[2].buttons[1].separatorBefore, true);
		assert.equal(opened[2].buttons[1].role, "destructive");
		assert.equal(opened[2].buttons[1].disabled, true);
		host.emit(0, "dialog", { id: opened[1], button: null, text: "" });
		render(null);
	}
});

/** iOS のボタンを持つホスト。 */
const controls = {
	"button:menu-bordered": { width: 0, height: 36, options: ["tint"] },
	"button:menu-prominent": { width: 0, height: 36, options: ["tint"] },
	"button:menu-plain": { width: 0, height: 36, options: ["tint"] },
};

test("Toolbar のボタンはメニューを持ち、表示時の項目を閉じた後に一度だけ実行する", () => {
	engine.hostInfo = { name: "ios", dialogs: { menu: true }, controls };
	const events: string[] = [];
	const item = {
		label: "変更", checked: true,
		onPress() {
			takeGesture(runtime.gesture, "copy");
			assert.throws(() => takeGesture(runtime.gesture, "copy"));
			events.push(this.label);
		},
	};
	const other = { label: "削除", destructive: true, onPress: () => events.push("削除") };
	const items = [item, other];
	const ref = { current: null };
	const draw = () => render(jsx(Toolbar, {
		title: "一覧", trailing: jsx(MenuButton, {
			variant: "bordered", title: "選択肢", ref, items, children: "操作",
			onOpen: () => events.push("開く"), onClose: () => events.push("閉じる"),
		}),
	}));

	draw();

	const button = find("ruvo-system-bordered");
	const spec = JSON.parse(String(button.props["data-control"]));

	assert.ok(ref.current);
	assert.equal(find("ruvo-toolbar-top").props.role, "toolbar");
	assert.equal(spec.variant, "menu-bordered");
	assert.deepEqual(spec.items, ["操作"]);
	assert.deepEqual(JSON.parse(spec.text), {
		title: "選択肢", items: [
			{ label: "変更", checked: true }, { label: "削除", destructive: true },
		],
	});
	host.emit(button.id, "menuopen", {});
	assert.equal(button.props["aria-expanded"], true);
	items.reverse();
	draw();
	assert.equal(JSON.parse(String(button.props["data-control"])).text, spec.text);
	assert.deepEqual(events, ["開く"]);
	host.emit(button.id, "menuclose", { index: 0 });
	host.emit(button.id, "menuclose", { index: 0 });
	assert.equal(button.props["aria-expanded"], false);
	assert.deepEqual(events, ["開く", "閉じる", "変更"]);
	assert.equal(calls.length, 0);
	render(null);
	assert.equal(ref.current, null);
});

test("項目が無効なときや選ばずに閉じたときは実行しない", () => {
	engine.hostInfo = { name: "ios", controls };
	const events: string[] = [];
	const items = [{ label: "使えない", disabled: true, onPress: () => events.push("選択") }];

	for (const variant of ["prominent", "plain"]) {
		render(jsx(MenuButton, {
			variant, items, children: "操作", onClose: () => events.push("閉じる"),
		}));

		const button = find("ruvo-native-size");

		host.emit(button.id, "menuopen", {});

		host.emit(button.id, "menuclose", { index: variant === "prominent" ? 0 : null });
	}

	assert.deepEqual(events, ["閉じる", "閉じる"]);
	render(null);
});

test("側の指定、独自の中身、OS の非対応時には通常のボタンも使える", () => {
	const items = [{ label: "変更", onPress: () => {} }];

	for (const [name, props] of [
		["ios", { native: false }], ["ios", { placement: "top" }],
		["ios", { children: jsx("text", { children: "図" }) }], ["android", {}],
	] as const) {
		engine.hostInfo = { name, controls };
		render(jsx(MenuButton, { items, children: "操作", variant: "bordered", ...props }));
		assert.equal(find("ruvo-system-bordered").props["data-control"], undefined);
	}

	render(null);
});
