// 一覧の端の通知と、スクロールで覚えた行の大きさの保持範囲を調べる。
import assert from "node:assert/strict";
import { beforeEach, test } from "node:test";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render, VirtualList } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { runtime } = await import("ruvo/runtime");

beforeEach(() => render(null));

const items = Array.from({ length: 10 }, (_, i) => i);

/** 値をそのまま表示する。 */
const renderItem = (item: number) => jsx("text", { children: item });

/** 実際の端末には触れず、スクロールの通知だけを渡す。 */
function scroll(top: number, left = 0): void {
	host.emit(host.root!.id, "scroll", { left, top });
}

test("並べ替えの確定時だけ先頭の行を追わず、次の実測から位置の補正を戻す", () => {
	const range = { limit: -1 };
	const props = {
		data: items, keyExtractor: (n: number) => n, height: 100, estimatedItemSize: 40, renderItem,
		ruvoScrollRange: range,
	};
	render(jsx(VirtualList<number>, props));
	assert.equal(host.root!.props["data-ruvo-anchor"], "y");
	assert.equal(range.limit, 300);
	assert.equal("ruvoScrollRange" in host.root!.props, false);

	const moved = { ...props, data: [1, 2, 3, 0, ...items.slice(4)], ruvoReordered: true };
	render(jsx(VirtualList<number>, moved));
	assert.equal(host.root!.props["data-ruvo-anchor"], "y");
	assert.equal(host.root!.props.ruvoReorder, true);
	assert.equal("ruvoReordered" in host.root!.props, false);

	const row = host.root!.children.find(child => child.props["data-ruvo-measure"]);
	assert.ok(row);
	host.emit(row.id, "measure", { width: 100, height: 52 });
	assert.equal(host.root!.props["data-ruvo-anchor"], "y");
	assert.equal(range.limit, 312);

	render(jsx(VirtualList<number>, { ...props, data: [0] }));
	assert.equal(range.limit, 0);
	assert.equal(host.root!.props.ruvoReorder, undefined);
});

for (const threshold of [0, undefined]) {
	const mode = threshold === undefined ? "行数" : "距離";

	test("末尾通知は同じ件数なら端に戻っても判定方法を変えても一度だけ " + mode, () => {
		let ends = 0;

		/** 行数と距離を選び、途中で件数も変える。 */
		function draw(data: number[], distance: number | undefined): void {
			render(jsx(VirtualList<number>, {
				data, itemSize: 100, height: 100, renderItem,
				onEndReachedThreshold: distance,
				onEndReached: () => { ends++; },
			}));
		}

		draw(items, threshold);
		scroll(900);
		assert.equal(ends, 1);
		scroll(0);
		scroll(900);
		draw(items, threshold === undefined ? 0 : undefined);
		assert.equal(ends, 1);

		draw([], threshold);
		draw(items, threshold);
		scroll(900);
		assert.equal(ends, 2);
	});
}

test("複数列で最後の行に値が増えたときも件数の変化を知らせる", () => {
	const ends: number[] = [];

	/** 二列に並べて行数の変わらない追加を試す。 */
	function draw(length: number): void {
		render(jsx(VirtualList<number>, {
			items: items.slice(0, length), itemSize: 100, height: 200, numColumns: 2, renderItem,
			onEndReached: () => { ends.push(length); },
		}));
	}

	draw(3);
	draw(4);
	draw(4);
	assert.deepEqual(ends, [3, 4]);
});

for (const horizontal of [false, true]) {
	test("同じ行内で先頭に戻ったことを表示寸法の変更後も拾う " + (horizontal ? "横" : "縦"), () => {
		let starts = 0;
		let renders = 0;

		/** しきい値を変えて途中の位置を先頭の範囲から外す。 */
		function draw(extent: number): void {
			render(jsx(VirtualList<number>, {
				items, itemSize: 100, height: extent, width: extent, horizontal,
				onStartReachedThreshold: 0.5,
				onStartReached: () => { starts++; },
				renderItem: (item: number) => {
					renders++;
					return renderItem(item);
				},
			}));
		}

		draw(100);
		const before = renders;

		scroll(30, 30);
		assert.equal(renders, before);
		draw(40);
		assert.equal(starts, 1);
		scroll(0, 0);
		assert.equal(starts, 2);
	});
}

/** 実測値を持つ表が項目の削除で縮んだか、保存件数で確かめる。 */
function recorded(): number {
	assert.equal(runtime.tree?.kind, "group");

	for (const hook of runtime.tree.hooks.values()) {
		if (hook.kind === "state" && hook.value instanceof Map) {
			return hook.value.size;
		}
	}

	throw new Error("行の大きさを保存する表がない");
}

for (const keyed of [true, false]) {
	test("可変高の一覧が縮んだら消えた行の大きさを手放す " + (keyed ? "明示キー" : "位置キー"), () => {
		const rows = Array.from({ length: 300 }, (_, i) => i);

		/** 行の見積もりと実測値を同じにして、全行を一度ずつ測る。 */
		function draw(length: number): void {
			render(jsx(VirtualList<number>, {
				items: rows.slice(0, length), height: 100, estimatedItemSize: 50, renderItem,
				keyOf: keyed ? (item: number) => "行" + item : undefined,
			}));
		}

		draw(300);

		for (let i = 0; i < rows.length; i += 3) {
			scroll(i * 50);

			for (const row of [...host.root!.children]) {
				if (row.props["data-ruvo-measure"]) {
					host.emit(row.id, "measure", { width: 100, height: 50 });
				}
			}
		}

		assert.equal(recorded(), 300);
		draw(30);
		assert.equal(recorded(), 30);
		draw(0);
		draw(1);
		assert.equal(recorded(), 0);
	});
}
