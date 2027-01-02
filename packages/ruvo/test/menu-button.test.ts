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

const { ContextMenu, MenuButton, render } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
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

test("iOS で OS の位置決めを明示するとボタンの枠を渡す", async () => {
	engine.hostInfo = { name: "ios", dialogs: { menu: true } };
	render(jsx(MenuButton, {
		native: true, items: [{ label: "変更", onPress: () => {} }], children: "操作",
	}));
	host.emit(host.find((node) => node.tag === "button").id, "click");
	await measure(box);

	const [opened] = calls.splice(0);

	assert.equal(opened[0], "dialog");
	assert.deepEqual(opened[2].anchor, [30, 360, 96, 44]);
	host.emit(0, "dialog", { id: opened[1], button: null, text: "" });
	render(null);
});
