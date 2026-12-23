// 再配置、挿入、削除を組み合わせて差分命令と要素の同一性を検証する。
import assert from "node:assert/strict";
import { test } from "node:test";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render, Text, View } = await import("velix");
const { jsx } = await import("velix/jsx-runtime");

/** 兄弟の新しい順序を描画し、移動に必要な挿入命令数を返す。 */
function arrange(keys: number[]): number {
	const children = keys.map((key) => jsx(Text, { children: key }, key));

	host.batches.length = 0;
	render(jsx(View, { children }));
	assert.deepEqual(host.root?.children.map((n) => Number(n.children[0]!.text)), keys);
	return host.batches.flat().filter(([op]) => op === "insert").length;
}

test("先頭の要素を末尾に回すときは移動一回、同じ並びの再描画は命令なし", () => {
	arrange([1, 2, 3, 4, 5]);
	const original = host.root!.children[0]!;

	assert.equal(arrange([2, 3, 4, 5, 1]), 1);
	assert.equal(host.root!.children.at(-1), original);
	assert.equal(arrange([2, 3, 4, 5, 1]), 0);
	assert.equal(host.batches.length, 0);
});

test("重複キーを通知し、直前のツリーで描画を続けられる", () => {
	arrange([1, 2, 3]);
	const before = host.dump();

	assert.throws(() => arrange([1, 1]), /key/);
	assert.equal(host.dump(), before);
	arrange([3, 2, 1]);
});

test("異なる長さと並びを連続して適用する", () => {
	let seed = 123;

	/** 検証内容を毎回再現できるよう、同一の初期値を使う。 */
	function sample(): number {
		seed = (Math.imul(1664525, seed) + 1013904223) >>> 0;
		return seed / 4294967296;
	}

	for (let round = 0; round < 500; round++) {
		const keys = Array.from({ length: 24 }, (_, i) => i).filter(() => sample() > 0.3);

		for (let i = keys.length - 1; i > 0; i--) {
			const j = Math.floor(sample() * (i + 1));

			[keys[i], keys[j]] = [keys[j]!, keys[i]!];
		}

		arrange(keys);
	}

	arrange([]);
});

test("同じ先頭を残してからの入れ替え、末尾の削除と再追加でキーの所有者を保つ", () => {
	arrange([1, 2, 3, 4]);
	const [first, second, third, fourth] = host.root!.children;

	assert.equal(arrange([1, 2, 4, 3]), 1);
	assert.equal(host.root!.children[2], fourth);
	assert.equal(host.root!.children[3], third);
	assert.equal(arrange([1, 2]), 0);
	assert.equal(host.root!.children[0], first);
	assert.equal(host.root!.children[1], second);
	assert.equal(arrange([1, 2, 3]), 2);
	assert.notEqual(host.root!.children[2], third);
	const snapshot = host.dump();

	assert.throws(() => arrange([1, 2, 3, 2]), /重複/);
	assert.equal(host.dump(), snapshot);
});
