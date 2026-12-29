// 表示の切り替えと、子が使う処理や Provider の値が同じ描画で確定することを確かめる。
import assert from "node:assert/strict";
import { test } from "node:test";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { createContext, render, state, useContext, useEffect, useState } = await import("ruvo");
const { useLayoutEffect, useReducer } = await import("ruvo/state");
const { jsx } = await import("ruvo/jsx-runtime");

/** 先に評価した兄弟の変更も取り消すため、最後に失敗する。 */
function Last({ fail }: { fail: boolean }): null {
	if (fail) {
		throw new Error("描画失敗");
	}

	return null;
}

test("通常の再評価で兄弟が失敗したら、購読中の関数は前の値を使い続ける", () => {
	const label = state("前");
	const tick = state(0);
	const log: string[] = [];

	/** 描画では読まない状態を、購読とレイアウトの両方で使う。 */
	function Reader({ name }: { name: string }) {
		useEffect(() => { log.push(`通常${name}${tick.value}`); });
		useLayoutEffect(() => { log.push(`配置${name}${tick.value}`); }, undefined, []);
		return jsx("text", { children: name });
	}

	render(() => jsx("view", { children: [
		jsx(Reader, { name: label.value }), jsx(Last, { fail: label.value === "失敗" }),
	] }));
	assert.throws(() => { label.value = "失敗"; }, /描画失敗/);
	tick.value++;
	assert.deepEqual(log, ["配置前0", "通常前0", "配置前1", "通常前1"]);
	assert.match(host.dump(), /前/);
	label.value = "後";
	tick.value++;
	assert.deepEqual(log.slice(-2), ["配置後2", "通常後2"]);
});

test("兄弟の描画に失敗したら、表示中のボタンは前の reducer で値を更新する", () => {
	/** 増やす量は描画時の属性から受け取る。 */
	function Reader({ step }: { step: number }) {
		const [value, dispatch] = useReducer((n: number, amount: number) => n + step * amount, 0);

		return jsx("button", { onPress: () => dispatch(1), children: `${value} / ${step}` });
	}

	/** 更新処理を作った後で、兄弟の描画に失敗させる。 */
	function draw(step: number, fail = false): void {
		render(jsx("view", { children: [jsx(Reader, { step }), jsx(Last, { fail })] }));
	}

	draw(1);
	const button = host.find((node) => node.tag === "button");

	assert.throws(() => draw(100, true), /描画失敗/);
	host.emit(button.id, "click");
	assert.match(host.dump(), /"1 \/ 1"/);
	draw(2);
	host.emit(button.id, "click");
	assert.match(host.dump(), /"3 \/ 2"/);
});

test("render が失敗した後の部分更新は、表示中の Provider の値と購読関数だけを使う", () => {
	const theme = createContext("既定");
	const tick = state(0);
	const signal = state(0);
	const log: string[] = [];

	/** 直接表示した値と比較できるよう、Context の値にも目印を付ける。 */
	function Reader() {
		const value = useContext(theme);

		useEffect(() => { log.push(value + signal.value); });
		return jsx("text", { children: value + tick.value });
	}

	/** 先に直接表示し、後ろに Provider と例外を出す部品を並べる。 */
	function App({ value }: { value: string }) {
		return jsx("view", { children: [
			jsx("text", { children: value }),
			jsx(theme.Provider, { value, children: jsx(Reader, {}) }),
			jsx(Last, { fail: value === "失敗" }),
		] });
	}

	render(jsx(App, { value: "前" }));
	assert.throws(() => render(jsx(App, { value: "失敗" })), /描画失敗/);
	signal.value++;
	assert.deepEqual(log, ["前0", "前1"]);
	tick.value++;
	assert.match(host.dump(), /"前".*"前1"/);
	render(jsx(App, { value: "後" }));
	assert.match(host.dump(), /"後".*"後1"/);
});

test("同じ位置の Provider を切り替えると既定値と外の値を選び直し、子の状態は保つ", () => {
	const first = createContext("既定1");
	const second = createContext("既定2");
	const switchTo = state(false);
	let count = 0;

	/** 初期化の回数で子が作り直されていないことを確認する。 */
	function Reader() {
		const [instance] = useState(() => ++count);

		return jsx("text", { children: [useContext(first), useContext(second), instance].join("/") });
	}

	const child = jsx(Reader, {});

	render(() => jsx(first.Provider, {
		value: "外",
		children: jsx(switchTo.value ? second.Provider : first.Provider, { value: "内", children: child }),
	}));
	assert.match(host.dump(), /内\/既定2\/1/);
	switchTo.value = true;
	assert.match(host.dump(), /外\/内\/1/);
	switchTo.value = false;
	assert.match(host.dump(), /内\/既定2\/1/);
});

test("Provider の値の更新は、参照する子だけを同じ描画で評価する", () => {
	const unit = createContext("個");
	const name = state("枚");
	let reads = 0;
	let parents = 0;

	/** この部品だけが参照する。 */
	function Reader() {
		reads++;
		return jsx("text", { children: useContext(unit) });
	}

	/** 参照しない中間の部品。 */
	function Middle() {
		parents++;
		return jsx(Reader, {});
	}

	render(() => jsx(unit.Provider, { value: name.value, children: jsx(Middle, {}) }));
	host.batches.length = 0;
	name.value = "本";
	assert.equal(host.batches.length, 1);
	assert.match(host.dump(), /本/);
	assert.deepEqual({ reads, parents }, { reads: 2, parents: 1 });
});
