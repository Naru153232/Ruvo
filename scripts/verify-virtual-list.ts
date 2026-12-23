/**
 * VirtualList が見えている行だけを作り、通知された大きさとスクロール位置に合わせて入れ替えるか確かめる。
 * Engine は SDK のテストと同じ代役を使う。行の大きさの通知と位置の保持(Engine 側)は扱わない。
 *
 * 実行: node --experimental-strip-types scripts/verify-virtual-list.ts
 */
import assert from "node:assert/strict";
import { installMockHost } from "../packages/velix/test/mock-host.ts";
import type { MockNode } from "../packages/velix/test/mock-host.ts";

const host = installMockHost();
const { render, Text, VirtualList } = await import("../packages/velix/src/index.ts");
const { jsx } = await import("../packages/velix/src/jsx-runtime.ts");

const items = Array.from({ length: 1000 }, (_, index) => `item ${index}`);
const renderItem = (item: string) => jsx(Text, { children: item });

/** 作られている行。前後の余白は含めない。 */
function rows(): MockNode[] {
	return host.root!.children.slice(1, -1);
}

/** 行の中の文字。 */
function label(row: MockNode): string {
	return row.children[0]!.children[0]!.text;
}

// 大きさがそろった行。
render(jsx(VirtualList<string>, { items, itemSize: 40, height: 200, renderItem }));
assert.equal(label(rows()[0]!), "item 0");
assert(rows().length < 20, "全件は作らない");

host.emit(host.root!.id, "scroll", { left: 0, top: 4000 });
assert.equal(label(rows()[0]!), "item 96");
assert.equal(host.root!.children[0]!.props.style, "height: 3840px");

// 件数が減ったら、残りの末尾を表示する。
render(jsx(VirtualList<string>, { items: items.slice(0, 10), itemSize: 40, height: 200, renderItem }));
assert.equal(label(rows().at(-1)!), "item 9");

// 大きさが違う行。通知された大きさを、次の位置の計算に使う。
// key を変えて、前の一覧の位置と大きさを持ち越さない。

const variable = { items, estimatedItemSize: 50, height: 100, renderItem };

render(jsx(VirtualList<string>, { ...variable, key: "variable" }));
assert.equal(host.root!.props["data-velix-anchor"], "y");

host.emit(rows()[0]!.id, "measure", { width: 300, height: 100 });
host.emit(host.root!.id, "scroll", { left: 0, top: 500 });
assert.equal(label(rows()[0]!), "item 5");
assert.equal(host.root!.children[0]!.props.style, "height: 300px");

// 横向きは幅と left を使う。
render(jsx(VirtualList<string>, {
	items,
	itemSize: 40,
	width: 200,
	horizontal: true,
	renderItem,
	key: "horizontal",
}));
host.emit(host.root!.id, "scroll", { left: 4000, top: 0 });
assert.equal(label(rows()[0]!), "item 96");
assert.equal(host.root!.children[0]!.props.style, "width: 3840px");

console.log("VirtualList: ok");
