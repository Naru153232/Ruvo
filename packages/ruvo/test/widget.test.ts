/** `registerWidget()` の中身が、画面と別に動き続け、state と effect を保つことを検査する。 */
import assert from "node:assert/strict";
import { test } from "node:test";
import type { Child, Component } from "ruvo/jsx-runtime";
import type { Engine } from "ruvo/runtime";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as unknown as { __ruvo: Engine }).__ruvo;
const sent: { name: string; text: string }[] = [];
const commit = engine.commit;
/** 結果を返さずにためる一覧。なければその場で返す。 */
let held: number[] | undefined;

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

	if (held) {
		held.push(id);
	} else {
		engine.deviceResult!({ id, value: null });
	}
};
engine.hostInfo = { name: "ios", storage: false, widgets: true };

const {
	createContext, render, state, Text, useContext, useEffect, useState, View,
} = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { registerWidget, WidgetElement, Widgets } = await import("ruvo/widgets");
let count = 0;

/** 予約された描画と、完了の通知が終わるまで待つ。 */
const settle = () => new Promise((resolve) => setTimeout(resolve, 5));

/** ウィジェットの要素を1つ作る。 */
const widget = (name: string, children: Child) =>
	jsx(WidgetElement, { name, title: "確認", children }, name);

/** 重ならない名前で登録し、記録を空にする。 */
function register(content: Component): string {
	const name = `w-${count++}`;

	sent.length = 0;
	registerWidget(() => widget(name, jsx(content, {})));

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
	const names = Array.from({ length: 100 }, (_, index) => `m-${index}`);

	registerWidget(() => names.map((name, index) => widget(name, jsx(Text, { children: index }))));
	sent.length = 0;
	await settle();
	assert.equal(sent.length, 100);
	assert.deepEqual(sent[99], { name: "m-99", text: "99" });
});

test("前の結果を待たずにまとめて送り、受付枠は使い切らない", async () => {
	const value = state(0);
	const names = Array.from({ length: 40 }, (_, index) => `b-${index}`);

	/** ためた結果をすべて返す。 */
	function release(): void {
		const ids = held!;

		held = undefined;
		ids.forEach((id) => engine.deviceResult!({ id, value: null }));
	}

	registerWidget(() => names.map((name) => widget(name, jsx(Text, { children: value.value }))));
	await settle();

	sent.length = 0;
	held = [];
	value.value = 1;
	await settle();
	assert.equal(sent.length, 32);

	// 待つ間に変わったものは、最後の中身だけを送る。
	value.value = 2;
	value.value = 3;
	release();
	await settle();

	for (const name of names) {
		assert.equal(sent.filter((item) => item.name === name).at(-1)!.text, "3");
	}

	assert.ok(sent.every(({ text }) => text !== "2"));
});

test("1 つの部品から複数を返し、変わったものだけを送る", async () => {
	const Unit = createContext("個");
	const shown = state(true);
	const log: string[] = [];
	let add!: () => void;

	/** 囲んだ値と、自分の後片付けを使う。 */
	function Last() {
		useEffect(() => () => { log.push("終了"); }, []);

		return jsx(Text, { children: useContext(Unit) });
	}

	sent.length = 0;
	registerWidget(() => {
		const [value, setValue] = useState(0);

		add = () => setValue((before) => before + 1);
		useEffect(() => { log.push("開始"); setValue(5); }, []);

		return jsx(Unit.Provider, { value: "枚", children: [
			widget("first", jsx(Text, { children: value })),
			widget("second", jsx(View, { children: ["計", value > 5 ? "多い" : "少ない"] })),
			shown.value && widget("third", jsx(Last, {})),
		] });
	});
	await settle();
	assert.deepEqual(sent.filter(({ name }) => name !== "first"), [
		{ name: "second", text: "計少ない" }, { name: "third", text: "枚" },
	]);
	assert.equal(sent.filter(({ name }) => name === "first").at(-1)!.text, "5");

	sent.length = 0;
	add();
	await settle();
	assert.deepEqual(sent, [{ name: "first", text: "6" }, { name: "second", text: "計多い" }]);

	shown.value = false;
	await settle();
	assert.equal(sent.length, 2);
	assert.deepEqual(log, ["開始", "終了"]);
});

test("1 つの失敗は、ほかのウィジェットを止めない", async (t) => {
	const log = t.mock.method(console, "error", () => {});
	const value = state(0);
	let cleaned = 0;

	/** 1 のときだけ失敗する。 */
	function Broken() {
		const [first] = useState(value.value);

		useEffect(() => () => { cleaned++; }, []);

		if (value.value === 1) {
			throw new Error("壊れた中身");
		}

		return jsx(Text, { children: `${first}-${value.value}` });
	}

	sent.length = 0;
	registerWidget(() => [
		widget("broken", jsx(Broken, {})),
		widget("fine", jsx(Text, { children: value.value })),
	]);
	await settle();
	value.value = 1;
	await settle();
	assert.deepEqual(sent.slice(2), [{ name: "fine", text: "1" }]);
	assert.equal(log.mock.callCount(), 1);
	value.value = 2;
	await settle();
	assert.deepEqual(sent.slice(3), [{ name: "broken", text: "0-2" }, { name: "fine", text: "2" }]);
	assert.equal(cleaned, 0);
});

test("置けない所の要素と、重なる名前は知らせる", async (t) => {
	const log = t.mock.method(console, "error", () => {});
	const text = jsx(Text, { children: "文字" });

	sent.length = 0;
	registerWidget(() => text);
	registerWidget(() => widget("outer", widget("inner", text)));
	registerWidget(() => [widget("same", text), [widget("same", text)]]);
	await settle();
	assert.equal(log.mock.callCount(), 3);
	assert.deepEqual(sent, [{ name: "same", text: "文字" }]);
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
