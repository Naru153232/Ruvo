// ホストの対応状況、見た目の指定、退場時の通知で、画面の出し方が正しく変わることを確認する。
import assert from "node:assert/strict";
import { test } from "node:test";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as any).__ruvo;
const { render, Modal, Sheet, Drawer, Dialog, Text } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

host.emit(0, "viewport", { width: 400, height: 800 });

/** 通常のシートだけを持つ旧ホストと、新しいホストを切り替える。 */
function support(options = ["modal", "dialog", "drawer", "drawer-right"]): void {
	const controls = { sheet: { width: 0, height: 0, options } };

	engine.hostInfo = { ...engine.hostInfo, controls };
}

/** 面に付けた印を読む。 */
function sheet() {
	const node = host.find((node) => Boolean(node.props["data-control"]));

	return { id: node.id, ...JSON.parse(String(node.props["data-control"])) };
}

for (const [kind, Panel] of Object.entries({ modal: Modal, dialog: Dialog, drawer: Drawer, sheet: Sheet })) {
	test(kind + " は OS を優先し、非対応と明示的な選択と装飾で描き分ける", () => {
		support();
		const props = { visible: true, children: jsx(Text, { children: "内容" }) };

		render(jsx(Panel, props));
		assert.equal(sheet().kind, "sheet");
		assert.equal(sheet().variant, kind === "sheet" ? undefined : kind);
		assert.match(host.dump(), /内容/);
		assert.doesNotMatch(host.dump(), /ruvo-animate-/);
		for (const option of [
			{ native: false }, { animationType: "none" }, { transparent: true },
			{ backdropColor: "#369" }, { styles: { panel: { padding: 32 } } },
			{ classNames: { overlay: "original" } },
		]) {
			render(jsx(Panel, { ...props, ...option }));
			assert.doesNotMatch(host.dump(), /data-control/);
			assert.match(host.dump(), /内容/);
		}
		support([]);
		render(jsx(Panel, props));
		assert.equal(host.dump().includes("data-control"), kind === "sheet");
		render(null);
	});
}

test("右側の面でも装飾が効き、閉じ始めた後の要求は無視する", () => {
	support();
	let calls = 0;
	const props = {
		side: "right", visible: true, onRequestClose: () => { calls++; },
		children: "直前の内容",
	};

	render(jsx(Drawer, { ...props, closeOnBackdrop: false }));
	assert.equal(sheet().min, "fixed");
	host.emit(sheet().id, "control", { phase: "change", value: 1 });
	assert.equal(calls, 0);
	render(jsx(Drawer, props));
	assert.equal(sheet().variant, "drawer-right");
	host.emit(sheet().id, "control", { phase: "change", value: 1 });
	assert.equal(calls, 1);
	render(jsx(Drawer, { ...props, visible: false, children: null }));
	assert.equal(sheet().text, "closing");
	assert.match(host.dump(), /直前の内容/);
	host.emit(sheet().id, "control", { phase: "change", value: 1 });
	assert.equal(calls, 1);
	render(jsx(Drawer, { ...props, classNames: { panel: "right-side" } }));
	assert.match(host.dump(), /right-side/);
	assert.doesNotMatch(host.dump(), /data-control/);
	render(null);
});
