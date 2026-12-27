// 重ねる部品に足した props が、通知と見た目の指定になることを検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render, Dialog, Modal } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

test("Modal reports showing and dismissing", async () => {
	const seen: string[] = [];
	const props = {
		onShow: () => seen.push("show"),
		onDismiss: () => seen.push("dismiss"),
	};

	render(jsx(Modal, { ...props, visible: true }));
	await new Promise((done) => setTimeout(done, 0));
	render(jsx(Modal, { ...props, visible: false }));
	await new Promise((done) => setTimeout(done, 0));
	assert.deepEqual(seen, ["show"]);
	await new Promise((done) => setTimeout(done, 300));
	assert.deepEqual(seen, ["show", "dismiss"]);
});

test("Dialog colors the backdrop and can ignore presses on it", () => {
	const seen: string[] = [];

	render(jsx(Dialog, {
		visible: true,
		animationType: "fade",
		backdropColor: "#123",
		closeOnBackdrop: false,
		onRequestClose: () => seen.push("close"),
	}));
	assert.equal(host.root!.props.style, "background-color: #123");
	assert.match(String(host.root!.props.class), /ruvo-animate-fade/);
	host.emit(host.root!.id, "click");
	assert.deepEqual(seen, []);
});

test("A transparent Modal does not paint its panel", () => {
	render(jsx(Modal, { visible: true, transparent: true }));
	assert.equal(host.root!.children[0].props.style, "background-color: transparent");
});

test("背景を押した通知は、ダイアログを中に持つ要素に伝えない", () => {
	const seen: string[] = [];

	render(jsx("view", {
		onPress: () => seen.push("外側"),
		children: jsx(Dialog, { visible: true, onClose: () => seen.push("close") }),
	}));
	host.emit(host.root!.children[0]!.id, "click", { x: 0, y: 0 });
	assert.deepEqual(seen, ["close"]);
});
