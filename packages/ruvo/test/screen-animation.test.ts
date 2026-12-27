// `Screen` の `animation` が画面のクラスになり、戻る画面が消えるまで残ることを検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { Router, Screen, router } = await import("ruvo/router");

/** 指定した時間だけ待つ。 */
const wait = (ms = 0) => new Promise((done) => setTimeout(done, ms));
const page = () => jsx("view", {});
const pages = () => host.root!.children.map((node) => String(node.props.class ?? ""));

test("A screen enters and leaves with its animation", async () => {
	render(jsx(Router, {
		history: false,
		children: [
			jsx(Screen, { path: "/", component: page }),
			jsx(Screen, { path: "/next", component: page, animation: "zoom", animationDuration: 50 }),
		],
	}));
	router.push("/next");
	await wait();
	assert.match(pages()[1], /ruvo-screen-zoom/);
	router.back();
	await wait();
	assert.match(pages()[1], /ruvo-screen-zoom ruvo-leaving/);
	await wait(100);
	assert.equal(pages().length, 1);
});

test("animation none removes the screen at once", async () => {
	render(jsx("view", {}));
	render(jsx(Router, {
		history: false,
		animation: "none",
		children: [
			jsx(Screen, { path: "/", component: page }),
			jsx(Screen, { path: "/next", component: page }),
		],
	}));
	router.push("/next");
	await wait();
	router.back();
	await wait();
	assert.equal(pages().length, 1);
});
