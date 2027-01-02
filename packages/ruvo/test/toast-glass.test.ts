// 短い通知のガラス、位置、順番と表示時間を Engine の代役で確認する。
import assert from "node:assert/strict";
import { test } from "node:test";
import type { ToastOptions } from "ruvo/feedback";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as any).__ruvo;
const { FeedbackHost, showToast } = await import("ruvo/feedback");
const { render } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

/** 通知の更新と effect を終えてから、表示中の要素を返す。 */
async function shown() {
	await new Promise((resolve) => setImmediate(resolve));
	return host.root!.children[0]!;
}

test("iOS だけ通知のガラスを既定で使い、指定した種類と従来の表示を選べる", async (t) => {
	t.mock.timers.enable({ apis: ["setTimeout"] });
	render(jsx(FeedbackHost, {}));

	const cases: [string, ToastOptions, "regular" | "clear" | undefined][] = [
		["ios", {}, "regular"],
		["ios", { glass: false }, undefined],
		["ios", { glass: "clear" }, "clear"],
		["macos", {}, undefined],
		["android", {}, undefined],
		["windows", {}, undefined],
		["linux", {}, undefined],
		["web", {}, undefined],
		["web", { glass: true }, "regular"],
		["web", { glass: "clear" }, "clear"],
		["android", { glass: "regular" }, "regular"],
	];

	for (const [name, options, variant] of cases) {
		engine.hostInfo = { name };

		const hide = showToast("保存しました", options);
		const node = await shown();
		const classes = String(node.props.class).split(" ");

		assert.equal(node.tag, "view");
		assert.equal(node.props.role, "status");
		assert.equal(node.props["aria-live"], "polite");
		assert.equal(node.children[0]?.children[0]?.text, "保存しました");
		assert.ok(classes.includes("ruvo-toast-bottom"));
		assert.equal(classes.includes("ruvo-glass"), !!variant);
		assert.equal(classes.includes("ruvo-glass-clear"), variant === "clear");
		assert.equal(node.props["data-glass"], variant);
		assert.equal(node.props["data-glass-interactive"], undefined);
		assert.equal(node.props["data-tint"], undefined);
		assert.equal(node.props.pointerEvents, variant ? "none" : undefined);

		hide();
		assert.match(String((await shown()).props.class), /ruvo-leaving/);
		t.mock.timers.tick(200);
		assert.equal(await shown(), undefined);
	}
});

test("iOS で通知ごとに位置とスタイルを保ち、指定時間後に次へ進む", async (t) => {
	t.mock.timers.enable({ apis: ["setTimeout"] });
	engine.hostInfo = { name: "ios" };
	render(jsx(FeedbackHost, {}));
	showToast("実行中", {
		position: "top",
		style: { backgroundColor: "#336699", borderRadius: 12, color: "white" },
	});
	showToast("完了", {
		position: "center", glass: "clear", duration: 750, style: "font-size: 18px",
	});

	const first = await shown();

	assert.match(String(first.props.class), /ruvo-toast-top/);
	assert.equal(first.props["data-glass"], "regular");
	assert.equal(first.props["data-tint"], "#336699");
	assert.equal(first.props.style, "background-color: #336699; border-radius: 12px; color: white");
	t.mock.timers.tick(2999);
	assert.equal((await shown()).id, first.id);
	t.mock.timers.tick(1);

	const next = await shown();

	assert.notEqual(next.id, first.id);
	assert.match(String(next.props.class), /ruvo-toast-center/);
	assert.equal(next.props.style, "font-size: 18px");
	assert.equal(next.props["data-glass"], "clear");
	assert.equal(next.props["data-tint"], undefined);
	t.mock.timers.tick(749);
	assert.doesNotMatch(String((await shown()).props.class), /ruvo-leaving/);
	t.mock.timers.tick(1);

	const closing = await shown();

	assert.match(String(closing.props.class), /ruvo-leaving/);
	assert.equal(closing.id, next.id);
	assert.equal(closing.props["data-glass"], "clear");
	assert.equal(closing.props.pointerEvents, "none");
	t.mock.timers.tick(200);
	assert.equal(await shown(), undefined);
});

test("通知の CSS の色をガラスに渡し、無効なら元の指定だけを残す", async (t) => {
	t.mock.timers.enable({ apis: ["setTimeout"] });
	engine.hostInfo = { name: "ios" };
	render(jsx(FeedbackHost, {}));

	const style = "color: white; background-color: rgba(22, 33, 44, 0.7); padding: 8px";
	const first = showToast("ガラス", { style });
	const last = showToast("通常", { style, glass: false });
	const glass = await shown();

	assert.equal(glass.props["data-tint"], "rgba(22, 33, 44, 0.7)");
	assert.ok(String(glass.props.style).endsWith(style));
	first();

	const plain = await shown();

	assert.equal(plain.props.class, "ruvo-toast ruvo-toast-bottom");
	assert.equal(plain.props.style, style);
	assert.equal(plain.props["data-glass"], undefined);
	assert.equal(plain.props["data-tint"], undefined);
	last();
	await shown();
	t.mock.timers.tick(200);
	assert.equal(await shown(), undefined);
});
