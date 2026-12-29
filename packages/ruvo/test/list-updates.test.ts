// 表示位置と行の入れ替え、一覧と時刻表示の参照の付け替えを検証する。
import assert from "node:assert/strict";
import { beforeEach, test } from "node:test";
import type { ElementHandle, VNode } from "ruvo/jsx-runtime";
import type { ViewableItemsChanged, VirtualListHandle } from "ruvo/list";
import type { Engine } from "ruvo/runtime";
import type { SectionListHandle } from "ruvo/section-list";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as typeof globalThis & { __ruvo: Engine }).__ruvo;
const commit = engine.commit.bind(engine);
const commands: unknown[][] = [];

/** スクロールの向きと距離を取り出す。 */
engine.commit = (ops) => {
	commands.push(...ops.filter(([op]) => op === "command").map((op) => op.slice(2)));
	commit(ops.filter(([op]) => op !== "command"));
};

const { render, SectionList, TimelineView, VirtualList } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

beforeEach(() => {
	render(null);
	commands.length = 0;
});

/** 行の文字をそのままキーにも使う。 */
const rows = {
	itemSize: 50, width: 100, height: 100, overscan: 0,
	keyExtractor: (item: string) => item,
	renderItem: (item: string) => jsx("text", { children: item }),
};

test("同じ位置のキーの交換と並べ替えを知らせ、同じキーだけなら繰り返さない", () => {
	const events: ViewableItemsChanged<string>[] = [];
	/** 毎回別の配列と関数を渡す。 */
	function draw(data: string[]): void {
		render(jsx(VirtualList<string>, {
			...rows, data,
			onViewableItemsChanged: (info: ViewableItemsChanged<string>) => events.push(info),
		}));
	}

	draw(["a", "b"]);
	draw(["c", "d"]);
	draw(["d", "c"]);
	draw(["d", "c"]);
	assert.deepEqual(events.map(({ viewableItems }) => viewableItems.map((item) => item.key)), [
		["a", "b"], ["c", "d"], ["d", "c"],
	]);
	assert.deepEqual(events[1]!.changed.map(({ key, isViewable }) => [key, isViewable]), [
		["c", true], ["d", true], ["a", false], ["b", false],
	]);
	assert.deepEqual(events[2]!.changed.map(({ key, index }) => [key, index]), [["d", 0], ["c", 1]]);
});

test("初期位置と末尾から短くなった一覧の通知が表示中の行に一致する", () => {
	const data = Array.from({ length: 100 }, (_, i) => `行${i}`);
	const events: string[][] = [];

	/** 表示された値だけを記録する。 */
	function draw(items: string[]): void {
		render(jsx(VirtualList<string>, {
			...rows, items, initialScrollIndex: 25,
			onViewableItemsChanged: ({ viewableItems }: ViewableItemsChanged<string>) => {
				events.push(viewableItems.map(({ item }) => item));
			},
		}));
	}

	draw(data);
	host.emit(host.root!.id, "scroll", { left: 0, top: 4900 });
	draw(["短い", "一覧"]);
	assert.match(host.dump(), /短い.*一覧/);
	draw(data);
	draw([]);
	assert.deepEqual(events, [
		["行25", "行26"], ["行98", "行99"], ["短い", "一覧"], ["行0", "行1"], [],
	]);
});

/** 入れ物形式から関数形式へ移し、取り外しと再登録を確認する。 */
function switchRefs<T extends ElementHandle>(
	view: (ref?: { current: T | null } | ((value: T | null) => void)) => VNode,
): void {
	const first: { current: T | null } = { current: null };
	const calls: string[] = [];

	/** 前の参照を先に外したことも確かめる。 */
	function second(handle: T | null): void {
		assert.equal(first.current, null);
		calls.push(handle ? "登録" : "解除");
	}

	render(view(first));
	assert.ok(first.current);
	render(view(second));
	render(view(second));
	render(view());
	assert.deepEqual(calls, ["登録", "解除"]);
	render(view(first));
	assert.ok(first.current);
	render(null);
	assert.equal(first.current, null);
}

test("一覧、区画別の一覧、時刻表示は参照の付け替えと破棄を一度ずつ行う", () => {
	switchRefs<VirtualListHandle<string>>((ref) =>
		jsx(VirtualList<string>, { ...rows, ref, items: ["a"] }));
	switchRefs<SectionListHandle>((ref) =>
		jsx(SectionList<string>, { ...rows, ref, sections: [{ data: ["a"] }] }));
	switchRefs<ElementHandle>((ref) =>
		jsx(TimelineView, { ref, interval: 1000, paused: true, children: () => null }));
});

test("同じ参照を保ったままでも最新の軸、反転、区画の位置で移動する", () => {
	const list: { current: VirtualListHandle<string> | null } = { current: null };
	const sections: { current: SectionListHandle | null } = { current: null };

	render(jsx(VirtualList<string>, { ...rows, ref: list, items: ["a", "b"] }));
	const before = list.current!;

	before.scrollToOffset({ offset: 50 });
	render(jsx(VirtualList<string>, {
		...rows, ref: list, items: ["c", "d"], horizontal: true, inverted: true,
	}));
	assert.equal(list.current, before);
	before.scrollToItem({ item: "d", animated: true });
	render(jsx(SectionList<string>, { ...rows, ref: sections, sections: [{ data: ["a"] }] }));
	render(jsx(SectionList<string>, {
		...rows, ref: sections, sections: [{ data: ["a", "b"] }, { data: ["c"] }],
		horizontal: true, inverted: true,
	}));
	sections.current!.scrollToLocation({ sectionIndex: 1, itemIndex: 0 });
	assert.deepEqual(commands, [
		["scrollTo", null, 50, false], ["scrollTo", -50, null, true], ["scrollTo", -100, null, false],
	]);
});
