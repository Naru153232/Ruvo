// effect と ref の実行順、ルートの形、子の数え方、Slider の刻みを React や HTML の動作と比べる。
import assert from "node:assert/strict";
import { test } from "node:test";
import type { Child } from "velix";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { ErrorBoundary, Fragment, onAppEvent, render, state, useEffect, View } =
	await import("velix");
const { jsx } = await import("velix/jsx-runtime");
const { Slider } = await import("velix/controls");
const { formatCurrency, formatNumber } = await import("velix/format");
const { Children, forwardRef, useImperativeHandle, useLayoutEffect, useRef } =
	await import("velix/react");

const log: string[] = [];

/** 記録を取り出して空にする。 */
const take = (): string => log.splice(0).join(" ");

/** 描画と片付けを記録する部品。 */
function Node({ name, value, children }: { name: string; value?: number; children?: Child }): Child {
	useEffect(() => {
		log.push(`+${name}`);

		return () => log.push(`-${name}`) as never;
	}, [value]);

	return jsx(View, { ref: (it: unknown) => void log.push(`${it ? "r" : "x"}${name}`), children });
}

test("effect は子から順に実行し、更新では後片付けをすべて先に済ませる", () => {
	/** 三段の部品を表示する。 */
	const show = (value: number) => render(jsx(Node, {
		name: "a", value, children: [
			jsx(Node, { name: "b", value, children: jsx(Node, { name: "c", value }) }, "b"),
			jsx(Node, { name: "d", value }, "d"),
		],
	}));

	show(1);
	assert.equal(take(), "rc rb rd ra +c +b +d +a");
	show(2);
	assert.equal(take(), "xc xb xd xa rc rb rd ra -c -b -d -a +c +b +d +a");
	render(null);
	assert.equal(take(), "xa xb xc xd -a -b -c -d");
});

test("外れる部分の後片付けは親から順に、残る兄弟より先に行う", () => {
	/** 先頭は残し、後ろを外す。 */
	const show = (value: number, extra: boolean) => render(jsx(View, {
		children: [
			jsx(Node, { name: "a", value }, "a"),
			extra && jsx(Node, { name: "b", children: jsx(Node, { name: "c" }) }, "b"),
		],
	}));

	show(1, true);
	take();
	show(2, false);
	assert.equal(take(), "xb xc xa ra -b -c -a +a");
	render(null);
	take();
});

test("useImperativeHandle の操作は、どの部品の最初の effect からも呼べる", () => {
	const Child = forwardRef<{ name(): string }>((_props, ref) => {
		useImperativeHandle(ref, () => ({ name: () => "child" }), []);
		return jsx(View, {});
	});
	/** 後ろの兄弟の操作を呼ぶ。 */
	function Sibling({ target }: { target: { current: any } }): Child {
		useEffect(() => void log.push(`sibling:${target.current?.name()}`), []);
		return null;
	}
	/** 子の操作を呼ぶ。 */
	function Parent(): Child {
		const ref = useRef<any>(null);

		useEffect(() => void log.push(`parent:${ref.current?.name()}`), []);
		useLayoutEffect(() => void log.push(`layout:${ref.current?.name()}`), []);
		return jsx(View, { children: [jsx(Sibling, { target: ref }), jsx(Child as never, { ref })] });
	}
	render(jsx(Parent, {}));
	assert.equal(take(), "layout:child sibling:child parent:child");
	render(null);
});

test("ルートの部品は null、文字列、複数の子を返せて、要素一つに戻せる", () => {
	const shape = state<Child>(null);

	/** 状態のとおりに表示する。 */
	function App(): Child {
		useEffect(() => void log.push("effect"), []);
		return shape.value;
	}
	const one = (key: string) => jsx(View, { id: key }, key);

	render(jsx(App, {}));
	assert.equal(take(), "effect");
	assert.equal(host.dump(), "<view></view>");
	shape.value = one("a");
	assert.equal(host.dump(), "<view id=a></view>");
	const kept = host.root;

	shape.value = [one("b"), one("a")];
	assert.equal(host.dump(), "<view><view id=b></view><view id=a></view></view>");
	shape.value = [one("a"), "文字", one("b")];
	assert.equal(host.dump(), '<view><view id=a></view>"文字"<view id=b></view></view>');
	shape.value = "文字だけ";
	assert.equal(host.dump(), '<view>"文字だけ"</view>');
	shape.value = one("a");
	assert.equal(host.dump(), "<view id=a></view>");
	assert.notEqual(host.root, kept);
	shape.value = jsx(Fragment, { children: [one("a"), one("b")] });
	render(jsx(View, { id: "last" }));
	assert.equal(host.dump(), "<view id=last></view>");
	assert.equal(host.count(), 1);
});

test("ルートが何も返さない間も、キーをアプリ全体の購読先に渡す", () => {
	const stop = onAppEvent("keydown", (event) => {
		log.push(event.key);
		event.preventDefault();
	});

	render(null);
	assert.equal(host.emit(host.root!.id, "keydown", { key: "GoBack" }), true);
	assert.equal(take(), "GoBack");
	stop();
});

test("ルートの要素一つの並びから増減しても、要素と state を保つ", () => {
	const more = state(false);

	/** 後ろの要素だけを増減する。 */
	function App(): Child {
		return [jsx(View, { id: "a" }, "a"), more.value && jsx(View, { id: "b" }, "b")];
	}
	render(jsx(App, {}));
	const kept = host.root;

	more.value = true;
	assert.equal(host.root!.children[0], kept);
	more.value = false;
	assert.equal(host.root, kept);
	assert.equal(kept!.parent, null);
	assert.equal(host.count(), 1);
});

test("子に置けない値は、理由と場所が分かる例外にする", () => {
	const show = (child: unknown) => () => render(jsx(View, { children: child as Child }));

	assert.throws(show({ name: 1, age: 2 }), /オブジェクト.*name, age/);
	assert.throws(show([new Date(0)]), /Date/);
	assert.throws(show(() => null), /関数/);
	assert.throws(show(jsx(undefined as never, {})), /undefined.*import/);
	render(jsx(ErrorBoundary, {
		fallback: () => jsx(View, { id: "failed" }), children: { a: 1 } as never,
	}));
	assert.equal(host.dump(), "<view id=failed></view>");
	render(jsx(View, { children: 10n as never }));
	assert.equal(host.dump(), '<view>"10"</view>');
});

test("Children は React と同じく、null と真偽値も数える", () => {
	const children = [null, "a", [true, undefined, 1]] as Child;
	const seen: unknown[] = [];

	assert.equal(Children.count(children), 5);
	assert.equal(Children.count(null), 0);
	assert.equal(Children.count(undefined), 0);
	assert.equal(Children.count(false), 1);
	Children.forEach(children, (child, i) => void seen.push([child, i]));
	assert.deepEqual(seen, [[null, 0], ["a", 1], [null, 2], [null, 3], [1, 4]]);
	assert.deepEqual(Children.map(children, (child) => child), ["a", 1]);
	assert.deepEqual(Children.map(children, (_, i) => i), [0, 1, 2, 3, 4]);
	assert.deepEqual(Children.toArray(children), ["a", 1]);
	assert.deepEqual(
		Children.map([null, "a", "b"], (it) => it && jsx(View, {})).map((it) => (it as any).key),
		[".1", ".2"],
	);
});

/** Slider を表示し、操作で通知された値を返す。 */
function slide(props: Record<string, unknown>, act: "end" | number | string): number[] {
	const values: number[] = [];

	render(jsx(Slider, { ...props, onChange: (value: number) => values.push(value) } as never));

	if (typeof act === "number") {
		host.emit(host.root!.id, "pointerdown", { pointerId: 1, offsetX: act, width: 100 });
		host.emit(host.root!.id, "pointerup", { pointerId: 1 });
	} else {
		host.emit(host.root!.id, "keydown", { key: act });
	}

	return values;
}

test("Slider の値は刻みの桁に丸め、範囲の中の最後の段で止まる", () => {
	const tenth = { min: 0, max: 1, step: 0.1 };

	assert.deepEqual(slide({ ...tenth, value: 0 }, 30), [0.3]);
	assert.deepEqual(slide({ ...tenth, value: 0.2 }, "ArrowRight"), [0.3]);
	assert.deepEqual(slide({ ...tenth, value: 0.3 }, "ArrowLeft"), [0.2]);
	assert.deepEqual(slide({ min: 0, max: 0.3, step: 0.1, value: 0 }, "End"), [0.3]);
	assert.deepEqual(slide({ min: 0.05, max: 1, step: 0.1, value: 0.05 }, "ArrowUp"), [0.15]);
	assert.deepEqual(slide({ min: 0, max: 1e-6, step: 1e-7, value: 2e-7 }, "ArrowUp"), [3e-7]);

	const uneven = { min: 0, max: 10, step: 4 };

	assert.deepEqual(slide({ ...uneven, value: 0 }, 100), [8]);
	assert.deepEqual(slide({ ...uneven, value: 0 }, "End"), [8]);
	assert.deepEqual(slide({ ...uneven, value: 8 }, "ArrowRight"), []);
	assert.deepEqual(slide({ ...uneven, value: 10 }, "ArrowRight"), []);
	assert.deepEqual(slide({ ...uneven, value: 10 }, "ArrowLeft"), [8]);
	assert.deepEqual(slide({ ...uneven, value: 5 }, "ArrowRight"), [8]);
	assert.deepEqual(slide({ ...uneven, value: 5 }, "ArrowLeft"), [4]);
	assert.deepEqual(slide({ ...uneven, value: 4 }, "Home"), [0]);
});

test("Intl がなくても formatNumber の通貨に記号と桁を付ける", () => {
	const intl = globalThis.Intl;

	Reflect.deleteProperty(globalThis, "Intl");

	try {
		const usd = { style: "currency", currency: "USD" } as const;

		assert.equal(formatNumber("en", 5, usd), "$5.00");
		assert.equal(formatNumber("en", -1234.5, usd), "-$1,234.50");
		assert.equal(formatNumber("de", 5, { style: "currency", currency: "EUR" }), "5,00\u00a0€");
		assert.equal(formatNumber("en", 5, { style: "currency", currency: "JPY" }), "¥5");
		assert.equal(formatNumber("en", 5.25, { ...usd, maximumFractionDigits: 0 }), "$5");
		assert.equal(formatNumber("en", 1234, { ...usd, useGrouping: false }), "$1234.00");
		assert.throws(() => formatNumber("en", 5, { style: "currency" }), TypeError);
		assert.equal(formatCurrency("en", 5, "USD"), "$5.00");
	} finally {
		globalThis.Intl = intl;
	}
});
