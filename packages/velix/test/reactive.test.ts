// 依存の切り替え、再計算、解除、例外と無限更新からの復旧を検証する。
import assert from "node:assert/strict";
import { test } from "node:test";
import type { Computed } from "velix";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { batch, computed, effect, render, state, Text } = await import("velix");
const { jsx } = await import("velix/jsx-runtime");

test("計算は必要になるまで遅延し、参照しない状態は再計算を発生させない", () => {
	const price = state(1000);
	const quantity = state(2);
	const discount = state(0);
	const sale = state(false);
	let calls = 0;
	const subtotal = computed(() => {
		calls++;
		return price.value * quantity.value;
	});
	const total = computed(() => subtotal.value - (sale.value ? discount.value : 0));

	assert.equal(calls, 0);
	assert.equal(total.value, 2000);
	assert.equal(subtotal.value, 2000);
	assert.equal(calls, 1);
	discount.value = 100;
	sale.value = true;
	assert.equal(total.value, 1900);
	assert.equal(calls, 1);
	price.value = 500;
	assert.equal(total.value, 900);
	assert.equal(calls, 2);
});

test("条件付きの購読、入れ子の batch、二重解除", () => {
	const useFirst = state(true);
	const first = state(2);
	const second = state(9);
	const value = computed(() => useFirst.value ? first.value : second.value);
	const trace: number[] = [];
	let released = 0;
	const stop = effect(() => {
		trace.push(value.value);
		return () => { released++; };
	});
	const result = batch(() => {
		first.value = 4;
		batch(() => { useFirst.value = false; });
		second.value = 7;
		return 12;
	});

	assert.equal(result, 12);
	first.value = 8;
	second.value = 7;
	second.value = 10;
	stop();
	stop();
	second.value = 11;
	assert.deepEqual(trace, [2, 7, 10]);
	assert.equal(released, 3);
});

test("循環する計算値と自己更新を検出し、次の操作で復旧する", () => {
	const loop: Computed<number> = computed(() => loop.value + 1);

	assert.throws(() => loop.value, /循環/);
	const n = state(0);

	assert.throws(() => effect(() => { n.value++; }), /too many/);
	n.value = 1;
	assert.equal(n.value, 1);
	const message = state("ok");
	const label = computed(() => {
		if (message.value === "") {
			throw new Error("empty");
		}

		return message.value;
	});

	assert.equal(label.value, "ok");
	message.value = "";
	assert.throws(() => label.value, /empty/);
	message.value = "復旧";
	assert.equal(label.value, "復旧");
});

test("依存しない変更では描画せず、コンポーネントを破棄すると副作用が止まる", () => {
	const count = state(0);
	const hidden = state("a");
	const doubled = computed(() => count.value * 2);
	const events: string[] = [];
	let draws = 0;

	/** 状態ごとに副作用と画面で異なる依存を使う。 */
	function Sample() {
		draws++;
		effect(() => { events.push(hidden.value); });
		return jsx(Text, { children: doubled.value });
	}
	render(jsx(Sample, {}));
	hidden.value = "b";
	assert.equal(draws, 1);
	assert.deepEqual(events, ["a", "b"]);
	batch(() => { count.value++; count.value++; });
	assert.equal(draws, 2);
	assert.match(host.dump(), /"4"/);
	render(jsx(Text, { children: "完了" }));
	const calls = events.length;

	hidden.value = "c";
	count.value = 5;
	assert.equal(draws, 2);
	assert.equal(events.length, calls);
});

test("関数を値として持つ state は初期値を呼び出さない", () => {
	/** 初期化時には呼び出されない関数。 */
	const fn = () => 3;
	const value = state(fn);

	assert.equal(value.value, fn);
});
