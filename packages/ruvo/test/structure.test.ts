// 画面の構造の部品の動きと境界を検証する。
import assert from "node:assert/strict";
import { test } from "node:test";
import { installMockHost } from "./mock-host.ts";
import type { MockNode } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as any).__ruvo;
const commit = engine.commit.bind(engine);
let calls: unknown[][] = [];

/** 要素への命令は取り出し、画面の変更だけを代役に渡す。 */
engine.commit = (ops: any[][]) => {
	calls.push(...ops.filter((op) => op[0] === "command"));
	commit(ops.filter((op) => op[0] !== "command"));
};

const {
	Chart, DataTable, FormSection, ReorderableList, SplitView, TreeView, ViewThatFits, moveItem,
	render,
} = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { visibleRows } = await import("ruvo/tree-view");
const { sortRows } = await import("ruvo/data-table");
const { fitWidths } = await import("ruvo/split-view");
const { dropIndex } = await import("ruvo/reorderable-list");
const { pick } = await import("ruvo/view-that-fits");
const { niceTicks, slices } = await import("ruvo/chart-shapes");

host.emit(0, "viewport", { width: 1000, height: 800 });

/** 描き直しを待つ。 */
const drawn = () => new Promise((resolve) => setTimeout(resolve, 0));

/** クラスを持つ要素を探す。 */
const has = (name: string) => (node: MockNode) =>
	String(node.props.class ?? "").split(" ").includes(name);

/** クラスを持つ要素をすべて返す。 */
function all(name: string, node: MockNode | null = host.root): MockNode[] {
	if (!node) {
		return [];
	}

	return [...(has(name)(node) ? [node] : []), ...node.children.flatMap((child) => all(name, child))];
}

/** 中の文字をつなげる。 */
const textOf = (node: MockNode): string => node.text + node.children.map(textOf).join("");

test("FormSection は入れ子の子も行にして、出さない値を除く", async () => {
	render(jsx(FormSection, { title: "設定", children: ["A", false, [null, "B"]] }));
	await drawn();

	assert.deepEqual(all("ruvo-section-row").map(textOf), ["A", "B"]);
});

test("TreeView は開いた項目だけを並べ、右矢印で開く", async () => {
	const data = [{ id: "a", label: "a", children: [{ id: "b", label: "b" }] }];
	let expanded: string[] = [];

	assert.equal(visibleRows(data, new Set()).length, 1);
	assert.equal(visibleRows(data, new Set(["a"])).length, 2);
	render(jsx(TreeView, { data, onExpandedChange: (next: string[]) => (expanded = next) }));
	await drawn();
	host.emit(all("ruvo-tree-row")[0]!.id, "keydown", { key: "ArrowRight" });
	await drawn();

	const rows = all("ruvo-tree-row");

	assert.deepEqual(expanded, ["a"]);
	assert.equal(rows.length, 2);
	assert.equal(all("ruvo-tree")[0]!.props.role, "tree");
	assert.deepEqual(rows.map((row) => row.props.role), ["treeitem", "treeitem"]);
	assert.deepEqual(rows.map((row) => row.props["aria-level"]), [1, 2]);
});

test("DataTable は見出しで昇順と降順を切り替え、値のない行は後ろに置く", async () => {
	const columns = [{ key: "n", title: "数", sortable: true }];
	const data = [{ n: 2 }, { n: null }, { n: 1 }];
	const down = sortRows(data, columns, { key: "n", direction: "descending" });

	assert.deepEqual(down.map((row) => row.n), [2, 1, null]);
	render(jsx(DataTable, { columns, data, keyExtractor: (_: unknown, index: number) => index }));
	await drawn();

	const head = () => all("ruvo-table-sortable")[0]!.id;
	const shown = () => all("ruvo-table-row").map(textOf);

	host.emit(head(), "click", {});
	await drawn();
	assert.deepEqual(shown(), ["1", "2", ""]);
	host.emit(head(), "click", {});
	await drawn();
	assert.deepEqual(shown(), ["2", "1", ""]);
});

test("DataTable は件数が多いと、一部の行だけを作る", async () => {
	const data = Array.from({ length: 2000 }, (_, id) => ({ id }));

	render(jsx(DataTable, {
		columns: [{ key: "id", title: "番号" }], data, keyExtractor: (row: { id: number }) => row.id,
	}));
	await drawn();

	assert.ok(all("ruvo-table-row").length < 100);
});

test("SplitView は狭いと 1 欄だけを出し、戻ると前の欄を知らせる", async () => {
	const moved: string[] = [];

	render(jsx(SplitView, {
		sidebar: "s", content: "c", detail: "d", column: "detail", breakpoint: 2000,
		onColumnChange: (column: string) => moved.push(column),
	}));
	await drawn();

	assert.equal(all("ruvo-split-pane").length, 1);
	host.emit(all("ruvo-split-back")[0]!.id, "click", {});
	assert.deepEqual(moved, ["content"]);
});

test("fitWidths は残りの欄を残して縮め、入らなければ null", () => {
	const widths = { sidebar: 240, content: 300, inspector: 260 };
	const keys = ["sidebar", "content", "inspector"] as const;
	const fitted = fitWidths(widths, keys, 900)!;

	assert.ok(fitted.sidebar + fitted.content + fitted.inspector <= 660);
	assert.equal(fitWidths(widths, keys, 700), null);
	assert.equal(fitWidths(widths, keys, 1400), widths);
});

test("ReorderableList は矢印キーと Delete キーで知らせる", async () => {
	const moves: number[][] = [];
	const deleted: number[] = [];

	assert.deepEqual(moveItem(["a", "b", "c"], 0, 2), ["b", "c", "a"]);
	assert.equal(dropIndex([40, 40, 40], 0, 70), 2);
	assert.equal(dropIndex([40, 40, 40], 2, -15), 2);
	render(jsx(ReorderableList, {
		data: ["a", "b"],
		keyExtractor: (item: string) => item,
		renderItem: (item: string) => item,
		onMove: (from: number, to: number) => moves.push([from, to]),
		onDelete: (index: number) => deleted.push(index),
	}));
	await drawn();

	const grip = all("ruvo-reorder-grip")[0]!.id;

	host.emit(grip, "keydown", { key: "ArrowUp" });
	host.emit(grip, "keydown", { key: "ArrowDown" });
	host.emit(grip, "keydown", { key: "Delete" });

	assert.deepEqual(moves, [[0, 1]]);
	assert.deepEqual(deleted, [0]);
});

test("ViewThatFits は入る最初の子を選び、どれも入らなければ最後", () => {
	const sizes = { 0: 500, 1: 300 };

	assert.equal(pick({ room: 600, sizes, count: 2 }, 2), 0);
	assert.equal(pick({ room: 400, sizes, count: 2 }, 2), 1);
	assert.equal(pick({ room: 100, sizes, count: 3 }, 3), 2);
});

test("グラフは 1 件、負の値、空のデータで壊れない", async () => {
	assert.ok(niceTicks(5, 5).length > 1);
	assert.ok(niceTicks(-9, 24)[0]! <= -9);
	assert.deepEqual(niceTicks(0, 0).slice(0, 1), [0]);
	assert.equal(slices(100, 100, [-1, 0, null]).length, 0);
	assert.equal(slices(100, 100, [3]).length, 1);

	for (const type of ["bar", "line", "area", "point", "pie"] as const) {
		for (const values of [[], [5], [-3, null, 4]]) {
			const labels = values.map((_, index) => String(index));

			render(jsx(Chart, { type, labels, series: [{ name: "x", values }] }));
			await drawn();
			host.emit(all("ruvo-chart-plot")[0]!.id, "layout", { x: 0, y: 0, width: 300, height: 220 });
			await drawn();

			assert.equal(all("ruvo-chart-empty").length, values.length === 0 ? 1 : 0, `${type} ${values}`);
		}
	}
});
