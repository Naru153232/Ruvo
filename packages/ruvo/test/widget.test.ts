/** `<Widget>` の中身が、読んだ state や Provider の値に合わせて送り直されることを検査する。 */
import assert from "node:assert/strict";
import { test } from "node:test";
import type { Child } from "ruvo/jsx-runtime";
import type { Engine } from "ruvo/runtime";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as unknown as { __ruvo: Engine }).__ruvo;
const sent: { name: string; text: string }[] = [];
const commit = engine.commit;

/** ウィジェットの依頼だけを記録し、成功を返す。 */
engine.commit = (ops) => {
	const [first] = ops;

	if (first?.[0] !== "widget") {
		commit.call(engine, ops);
		return;
	}

	const [, id, method, name, input] = first as [string, number, string, string, string];

	assert.equal(method, "update");
	const texts = (JSON.parse(input).ops as unknown[][]).filter(([op]) => op === "text");

	sent.push({ name, text: texts.map((op) => op[2]).join("") });
	engine.deviceResult!({ id, value: null });
};
engine.hostInfo = { name: "ios", storage: false, widgets: true };

const { createContext, Fragment, render, state, Text, useContext, View } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { Widget } = await import("ruvo/widgets");

/** 予約された描画と、完了の通知が終わるまで待つ。 */
const settle = () => new Promise((resolve) => setTimeout(resolve, 5));

/** 画面の隣にウィジェットを置く。 */
function app(...contents: Child[]): void {
	render(() => jsx(Fragment, { children: [
		jsx(View, { children: "画面" }),
		...contents.map((children, index) =>
			jsx(Widget, { name: `w-${index}`, title: "確認", children }, index)),
	] }));
}

test("中身が読んだ state と Provider の値の変更だけを送り直す", async () => {
	const cups = state(1);
	const other = state(1);
	const Unit = createContext("杯");

	/** state と、画面から渡された単位を読む。 */
	function Cups() {
		return jsx(Text, { children: [cups.value, useContext(Unit)] });
	}

	/** 中身には関係のない state を読む。 */
	function Screen() {
		return jsx(Text, { children: other.value });
	}

	render(() => jsx(Unit.Provider, { value: "cups", children: [
		jsx(View, { children: jsx(Screen, {}) }),
		jsx(Widget, { name: "today", title: "今日", children: jsx(View, { children: jsx(Cups, {}) }) }),
	] }));
	await settle();
	assert.deepEqual(sent, [{ name: "today", text: "1cups" }]);
	// ウィジェットは画面に何も加えない。
	assert.equal(host.dump(), "<view><text>\"1\"</text></view>");

	other.value = 2;
	await settle();
	assert.equal(sent.length, 1);

	cups.value = 2;
	await settle();
	assert.deepEqual(sent[1], { name: "today", text: "2cups" });
	assert.equal(sent.length, 2);
});

test("8 個を超えても、すべてを送る", async () => {
	sent.length = 0;
	app(...Array.from({ length: 100 }, (_, index) => jsx(Text, { children: index })));
	await settle();
	// 1 個目は描画と同時に、残りは順に送る。
	assert.equal(sent.length, 100);
	assert.deepEqual(sent[99], { name: "w-99", text: "99" });
});

test("中身の失敗は記録し、画面とほかのウィジェットは続ける", async (t) => {
	const log = t.mock.method(console, "error", () => {});

	/** 必ず失敗する中身。 */
	function Broken(): never {
		throw new Error("壊れた中身");
	}

	sent.length = 0;
	app(jsx(Broken, {}), [jsx(Text, {}), jsx(Text, {})], jsx(Text, { children: "正常" }));
	await settle();
	assert.deepEqual(sent, [{ name: "w-2", text: "正常" }]);
	assert.equal(log.mock.callCount(), 2);
	assert.match(host.dump(), /画面/);
});

test("使えない環境では何も送らない", async () => {
	engine.hostInfo = { name: "web", storage: false };
	sent.length = 0;
	app(jsx(Text, { children: "開発版" }));
	await settle();
	assert.equal(sent.length, 0);
});
