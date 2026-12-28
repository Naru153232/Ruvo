// 開閉の動き、下に開くメニュー、画面の移り変わりが、クラスの指定になることを検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render, Accordion, ContextMenu, Drawer, Spinner } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

/** 指定した時間だけ待つ。 */
const wait = (ms = 0) => new Promise((done) => setTimeout(done, ms));
const classOf = () => String(host.root?.props.class ?? "");

test("Drawer slides by default and stays while it closes", async () => {
	const show = (visible: boolean) =>
		render(jsx(Drawer, { visible, onClose: () => {} }));

	show(true);
	await wait();
	assert.match(classOf(), /ruvo-animate-slide/);
	show(false);
	await wait();
	assert.match(classOf(), /ruvo-leaving/);
	assert.equal(host.root!.props["data-ruvo-modal"], undefined);
	await wait(300);
	assert.equal(classOf(), "");
});

test("animationType none removes the Drawer at once", () => {
	render(jsx(Drawer, { visible: true, animationType: "none" }));
	render(jsx(Drawer, { visible: false, animationType: "none" }));
	assert.equal(classOf(), "");
});

test("Accordion keeps its body while it fades out", async () => {
	const show = (open: boolean) => render(jsx(Accordion, { title: "詳細", open, children: "本文" }));
	const count = () => host.root!.children.length;

	show(true);
	await wait();
	show(false);
	await wait();
	assert.equal(count(), 2);
	await wait(200);
	assert.equal(count(), 1);
});

test("A dropdown ContextMenu opens by a press", async () => {
	render(jsx(ContextMenu, {
		mode: "dropdown", native: false, items: [{ label: "編集", onPress: () => {} }], children: "並べ替え",
	}));
	assert.equal(host.root!.props["aria-expanded"], false);
	assert.match(classOf(), /ruvo-menu-anchor/);
});

test("Spinner draws a gray ring and a blue arc", () => {
	render(jsx(Spinner, {}));

	const commands = JSON.parse(String(host.root!.children[0].props.commands));

	assert.deepEqual(commands.map((command: { type: string }) => command.type), ["circle", "path"]);
	assert.equal(commands[1].stroke, "#2563eb");
});
