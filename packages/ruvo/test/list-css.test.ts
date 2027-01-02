// CSS の class や親で決まった長さで一覧が仮想化し、指定のないときは全件を作らないことを調べる。
import assert from "node:assert/strict";
import { beforeEach, test } from "node:test";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render, VirtualList, ReorderableList } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

beforeEach(() => render(null));

const items = Array.from({ length: 10000 }, (_, i) => i);
const few = items.slice(0, 20);

/** 値をそのまま表示する。 */
const renderItem = (item: number) => jsx("text", { children: item });

/** 一覧の内側の計測を渡す。 */
function measure(height: number, contentHeight: number): void {
	host.emit(host.root!.id, "measure", { width: 100, height, contentWidth: 100, contentHeight });
}

/** 作った行の数。 */
function rows(name = "ruvo-virtual-list-row"): number {
	return host.root!.children.filter((child) => child.props.class === name).length;
}

test("height と itemSize を省いた一覧は、中身に合わせて伸びても全件を作らない", () => {
	render(jsx(VirtualList<number>, { data: items, renderItem, class: "tall" }));

	const first = rows();

	measure(440000, 440000);
	assert.equal(rows(), first);
	assert.ok(first < 100);
});

test("CSS で決まった高さを実測して、覆うだけの行を作る", () => {
	render(jsx(VirtualList<number>, { data: items, renderItem }));
	measure(88, 440000);

	const small = rows();

	measure(2000, 440000);
	assert.ok(small < 12);
	assert.ok(rows() > 45 && rows() < 60);
});

test("高さの指定がない長い並べ替え一覧は仮想化し、外側でスクロールするなら全行を作る", () => {
	const props = { data: items.slice(0, 500), renderItem, keyExtractor: (n: number) => n, onMove() {} };

	render(jsx(ReorderableList<number>, props));
	assert.ok(rows() < 100);
	measure(440, 22000);
	assert.ok(rows() < 30);
	measure(22000, 22000);
	assert.equal(rows(), 500);
});

test("短い並べ替え一覧は、CSS の高さに収まらないときだけ仮想一覧にする", () => {
	const props = { data: few, renderItem, keyExtractor: (n: number) => n, onMove() {} };

	render(jsx(ReorderableList<number>, props));
	measure(880, 880);
	assert.equal(rows("ruvo-reorder-row"), 20);
	assert.equal(rows(), 0);

	measure(100, 880);
	measure(100, 880);
	assert.ok(rows() > 0 && rows() < 20);
});
