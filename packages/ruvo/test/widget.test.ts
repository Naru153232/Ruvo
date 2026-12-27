/** `registerWidget()` の中身が、画面と別に動き続け、state と effect を保つことを検査する。 */
import assert from "node:assert/strict";
import { test } from "node:test";
import type { Component } from "ruvo/jsx-runtime";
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

const {
	createContext, render, state, Text, useContext, useEffect, useState, View,
} = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { registerWidget, Widgets } = await import("ruvo/widgets");
let count = 0;

/** 予約された描画と、完了の通知が終わるまで待つ。 */
const settle = () => new Promise((resolve) => setTimeout(resolve, 5));

/** 重ならない名前で登録し、記録を空にする。 */
function register(content: Component): string {
	const name = `w-${count++}`;

	sent.length = 0;
	registerWidget({ name, title: "確認", content });

	return name;
}

test("共有の state の変更だけを送り直し、画面には触れない", async () => {
	const cups = state(1);
	const other = state(1);
	const Unit = createContext("杯");

	/** 囲んだ値と state を読む。 */
	function Cups() {
		return jsx(Text, { children: [cups.value, useContext(Unit)] });
	}

	const name = register(() => jsx(Unit.Provider, { value: "cups", children: jsx(Cups, {}) }));

	render(() => jsx(Text, { children: other.value }));
	await settle();
	assert.deepEqual(sent, [{ name, text: "1cups" }]);
	assert.equal(host.dump(), "<text>\"1\"</text>");

	other.value = 2;
	await settle();
	assert.equal(sent.length, 1);

	cups.value = 2;
	await settle();
	assert.deepEqual(sent.slice(1), [{ name, text: "2cups" }]);

	// 画面を入れ替えても、登録したものは動き続ける。
	render(jsx(View, {}));
	cups.value = 3;
	await settle();
	assert.equal(sent.at(-1)!.text, "3cups");
});

test("useState を保ち、useEffect とその後片付けを実行する", async () => {
	const log: string[] = [];
	const visible = state(true);
	const target = state("a");
	let add!: () => void;

	/** 自分の state を持ち、購読を模した effect を使う。 */
	function Child({ id }: { id: string }) {
		const [value, setValue] = useState(0);

		add = () => setValue((before) => before + 1);
		useEffect(() => {
			log.push(`開始 ${id}`);
			setValue(10);

			return () => { log.push(`終了 ${id}`); };
		}, [id]);

		return jsx(Text, { children: `${id}${value}` });
	}

	register(() => {
		useEffect(() => { log.push("親"); }, []);

		return jsx(View, { children: visible.value ? jsx(Child, { id: target.value }) : "なし" });
	});
	await settle();
	assert.equal(sent.at(-1)!.text, "a10");
	assert.deepEqual(log, ["開始 a", "親"]);

	add();
	await settle();
	assert.equal(sent.at(-1)!.text, "a11");
	assert.equal(log.length, 2);

	target.value = "b";
	await settle();
	assert.equal(sent.at(-1)!.text, "b10");
	visible.value = false;
	await settle();
	assert.equal(sent.at(-1)!.text, "なし");
	assert.deepEqual(log.slice(2), ["終了 a", "開始 b", "終了 b"]);
});

test("effect だけが読む state では、中身を作り直さない", async () => {
	const quiet = state(0);
	let renders = 0;
	let runs = 0;

	register(() => {
		renders++;
		useEffect(() => {
			runs += quiet.value + 1;
		});

		return jsx(Text, { children: "同じ" });
	});
	await settle();
	quiet.value = 1;
	await settle();
	assert.deepEqual([renders, runs, sent.length], [1, 3, 1]);
});

test("キーを付けた部品は、並べ替えても state を保つ", async () => {
	const order = state(["a", "b"]);
	let next = 0;

	/** 作られた順の番号を覚える。 */
	function Row({ id }: { id: string }) {
		const [value] = useState(() => next++);

		return jsx(Text, { children: `${id}${value}` });
	}

	register(() => jsx(View, { children: order.value.map((id) => jsx(Row, { id }, id)) }));
	await settle();
	assert.equal(sent.at(-1)!.text, "a0b1");
	order.value = ["b", "a"];
	await settle();
	assert.equal(sent.at(-1)!.text, "b1a0");
});

test("8 個を超えても、すべてを送る", async () => {
	for (let index = 0; index < 100; index++) {
		registerWidget({ name: `m-${index}`, title: "確認", content: () => jsx(Text, { children: index }) });
	}

	sent.length = 0;
	await settle();
	assert.equal(sent.length, 100);
	assert.deepEqual(sent[99], { name: "m-99", text: "99" });
});

test("失敗は記録し、前の中身と effect を残して、直れば送り直す", async (t) => {
	const log = t.mock.method(console, "error", () => {});
	const broken = state(false);
	let cleaned = 0;

	register(() => {
		useEffect(() => () => { cleaned++; }, []);

		if (broken.value) {
			throw new Error("壊れた中身");
		}

		return jsx(Text, { children: "正常" });
	});
	await settle();
	broken.value = true;
	await settle();
	assert.equal(log.mock.callCount(), 1);
	assert.equal(sent.length, 1);
	broken.value = false;
	await settle();
	assert.deepEqual([sent.length, cleaned], [1, 0]);

	register(() => [jsx(Text, {}), jsx(Text, {})]);
	await settle();
	assert.equal(log.mock.callCount(), 2);
});

test("Widgets.update は一度だけ送り、使えない環境では部品も呼ばない", async () => {
	sent.length = 0;
	await Widgets.update("today", jsx(Text, { children: "直接" }));
	assert.deepEqual(sent, [{ name: "today", text: "直接" }]);

	engine.hostInfo = { name: "web", storage: false };
	register(() => assert.fail("呼ばれない"));
	await settle();
	assert.equal(sent.length, 0);
	await assert.rejects(Widgets.update("today", null), { code: "unavailable" });
});
