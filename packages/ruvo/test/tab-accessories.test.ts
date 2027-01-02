// 下タブの縮小と復帰、検索、サイドバーを実際のスクロール元から確認する。
import assert from "node:assert/strict";
import { afterEach, test } from "node:test";
import type { BottomAccessoryState, BottomTabsProps, BottomTabViewOptions } from "ruvo";
import { installMockHost } from "./mock-host.ts";
import type { MockNode } from "./mock-host.ts";

const host = installMockHost();
const {
	BottomSheet, BottomTab, BottomTabs, Dialog, Drawer, Modal, render, ScrollView, Sheet, VirtualList,
} = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { Router, Screen, router } = await import("ruvo/router");
const engine = (globalThis as any).__ruvo;
const items = [
	{ value: "home", label: "ホーム" },
	{ value: "library", label: "本棚", badge: 2 },
	{ value: "hidden", label: "非表示", hidden: true },
	{ value: "locked", label: "準備中", disabled: true },
	{ value: "search", label: "検索", role: "search" },
] as const;
const compact = { minimizeBehavior: "onScrollDown", minimizeStyle: "compact" } as const;

/** クラスを持つ要素を表示順で集める。 */
function all(name: string, node: MockNode = host.root!): MockNode[] {
	const own = String(node.props.class).split(" ").includes(name) ? [node] : [];

	return own.concat(node.children.flatMap((child) => all(name, child)));
}

/** 目的の要素にだけ通知を送る。 */
function scroll(top: number, source = "feed", left = 0): void {
	host.emit(all(source)[0]!.id, "scroll", { top, left });
}

/** classNames を指定していても読み上げ名から項目を判別できる。 */
function labels(): unknown[] {
	return all("ruvo-bottom-tab").map((tab) => tab.props["aria-label"]);
}

/** 下のタブの表示項目を押す。 */
function press(index: number): void {
	host.emit(all("ruvo-bottom-tab")[index]!.id, "press");
}

/** 配列で指定するタブを、型検査の対象となる属性で作る。 */
function show(props: Partial<BottomTabsProps>): void {
	render(jsx(BottomTabs, { items, value: "home", children: jsx(ScrollView, { class: "feed" }), ...props }));
}

afterEach(() => {
	render(jsx("view", {}));
	delete engine.hostInfo;
	host.emit(0, "viewport", { width: 390, keyboardHeight: 0 });
});

test("縦移動だけを積算し、上への反転、再押下、先頭への移動で展開する", () => {
	const states: BottomAccessoryState[] = [];
	const events: number[] = [];
	const options: BottomTabViewOptions = {
		...compact,
		accessory: (state) => {
			states.push(state);
			return jsx("text", { class: "player", children: state.placement });
		},
	};

	render(jsx(BottomTab.View, {
		options,
		children: items.map((item) => jsx(BottomTab.Item, {
			...item, name: item.value, title: item.label,
			children: item.value === "home" ? [
				jsx(ScrollView, { class: "feed", onScroll: (event: { top: number }) => events.push(event.top) }),
				jsx(ScrollView, { class: "carousel", horizontal: true }),
			] : item.label,
		})),
	}));

	const before = all("player")[0]!.id;

	scroll(6);
	scroll(0, "carousel", 25);
	assert.equal(states.at(-1)?.placement, "expanded");
	scroll(8);
	assert.deepEqual(labels(), ["ホーム", "検索"]);
	assert.equal(states.at(-1)?.placement, "inline");
	assert.equal(states.at(-1)?.selected, "home");
	assert.equal(states.at(-1)?.minimized, true);
	assert.equal(all("player")[0]?.id, before);

	const renders = states.length;

	scroll(43);
	scroll(0, "carousel", 0);
	scroll(36);
	assert.equal(states.length, renders);
	scroll(35);
	assert.equal(states.at(-1)?.minimized, false);
	assert.deepEqual(events, [6, 8, 43, 36, 35]);
	scroll(46);
	press(0);
	assert.equal(states.at(-1)?.placement, "expanded");
	scroll(54);
	scroll(0);
	scroll(-23);
	scroll(1);
	assert.equal(states.at(-1)?.placement, "expanded");
	assert.equal(all("player")[0]?.id, before);
	assert.deepEqual(labels(), ["ホーム", "本棚 2", "準備中", "検索"]);
	states.at(-1)?.select("hidden");
	states.at(-1)?.select("locked");
	states.at(-1)?.select("unknown");
	assert.equal(states.at(-1)?.selected, "home");
	states.at(-1)?.select("library");
	assert.equal(states.at(-1)?.selected, "library");
});

test("検索タブを縮小中も1つだけ置き、キーボード表示中も検索欄を保つ", () => {
	let searching = false;

	show({
		...compact, value: "search", accessory: "再生中",
		search: { value: "鳥" },
		renderSearch: (search, state) => {
			searching = state.searching;
			return jsx("input", { class: "query", value: search.value });
		},
		classNames: { compact: "small", search: "lookup", accessory: "player" },
	});

	const field = all("query")[0]!.id;

	assert.equal(searching, true);
	assert.equal(all("lookup").length, 1);
	scroll(12);
	assert.deepEqual(labels(), ["検索"]);
	assert.equal(all("small").length, 1);
	assert.equal(all("query")[0]?.id, field);
	host.emit(0, "viewport", { keyboardHeight: 200 });
	assert.equal(all("query")[0]?.id, field);
	assert.equal(all("player").length, 0);
	assert.deepEqual(labels(), []);
	host.emit(0, "viewport", { keyboardHeight: 0 });
	assert.equal(all("query")[0]?.id, field);
	assert.equal(all("player").length, 1);
	assert.equal(labels().length, 4);

	show({ value: "search", search: { value: "鳥", placeholder: "調べる" } });
	assert.equal(all("ruvo-search-input")[0]?.props.placeholder, "調べる");
	show({ value: "search", renderSearch: () => "検索を置換" });
	assert.match(host.dump(), /検索を置換/);
	show({ value: "home", renderSearch: () => "検索を置換" });
	assert.equal(all("ruvo-bottom-search").length, 0);
});

test("全隠しは縦の仮想一覧で動き、横の一覧や入れ子のタブでは反応しない", () => {
	const list = {
		data: Array.from({ length: 50 }, (_, i) => i), itemSize: 40, height: 240,
		renderItem: (item: number) => String(item),
	};

	show({
		minimizeBehavior: "onScrollDown",
		minimizeStyle: "hide",
		children: [
			jsx(VirtualList, { ...list, class: "vertical" }),
			jsx(VirtualList, { ...list, class: "shelf", horizontal: true }),
			jsx(BottomTabs, {
				items, value: "home", children: jsx(ScrollView, { class: "nested" }),
			}),
		],
	});
	scroll(0, "shelf", 55);
	scroll(30, "nested");
	assert.equal(labels().length, 8);
	scroll(48, "vertical");
	assert.equal(labels().length, 4);
	assert.equal(all("ruvo-bottom-compact").length, 0);
	scroll(40, "vertical");
	assert.equal(labels().length, 8);
});

test("幅が変わると縦のバーと上下の欄を出し、下に戻したときは再展開する", () => {
	const changed: string[] = [];

	host.emit(0, "viewport", { width: 375 });
	show({
		...compact, layout: "adaptive", appearance: "glass",
		sidebarHeader: ({ layout }) => "見出し " + layout,
		sidebarFooter: ({ select }) => jsx("button", { class: "next", onPress: () => select("library") }),
		onChange: (name) => changed.push(name),
		classNames: { sidebar: "rail", sidebarHeader: "start", sidebarFooter: "end", label: "caption" },
		styles: { sidebar: { width: 180 } },
	});
	scroll(16);
	assert.equal(all("ruvo-bottom-compact").length, 1);
	assert.equal(all("rail").length, 0);
	host.emit(0, "viewport", { width: 700 });
	assert.equal(labels().length, 4);
	assert.equal(all("caption").length, 4);
	assert.match(host.dump(all("start")[0]), /見出し side/);
	assert.match(String(all("rail")[0]?.props.style), /width: ?180px/);
	assert.equal(all("rail")[0]?.props["data-glass"], "regular");
	assert.equal(all("end").length, 1);
	host.emit(all("next")[0]!.id, "press");
	assert.deepEqual(changed, ["library"]);
	scroll(72);
	assert.equal(labels().length, 4);
	host.emit(0, "viewport", { width: 375 });
	assert.equal(all("rail").length, 0);
	assert.equal(labels().length, 4);
});

test("標準の面がない環境では手前の面のスクロールで背後のタブを動かさない", () => {
	engine.hostInfo = { name: "windows" };

	for (const overlay of [Modal, Dialog, Drawer, Sheet, BottomSheet]) {
		show({
			...compact,
			children: [
				jsx(ScrollView, { class: "feed" }),
				jsx(overlay, { visible: true, children: jsx(ScrollView, { class: "inner" }) }),
			],
		});
		scroll(30, "inner");
		assert.equal(labels().length, 4);
		scroll(24);
		assert.equal(labels().length, 2);
		scroll(0, "inner");
		assert.equal(labels().length, 2);
		scroll(0);
	}
});

test("OS の絵柄しかないタブは代替表示でも区別でき、共通の絵柄なら見出しを隠せる", () => {
	engine.hostInfo = { name: "windows" };
	show({
		labels: false,
		items: [
			{ value: "home", label: "家", systemIcon: "house" },
			{ value: "book", label: "本", systemIcon: "book", icon: jsx("text", { children: "B" }) },
			items[4],
		],
	});
	assert.equal(all("ruvo-bottom-label").length, 1);
	assert.match(host.dump(all("ruvo-bottom-label")[0]), /家/);
	assert.equal(all("ruvo-bottom-icon").length, 2);
});

test("iOS の標準バーを展開時に使い、縮小時は文字だけのタブも操作できる", () => {
	engine.hostInfo = { name: "ios", native: ["tabBar"] };
	show({
		...compact, labels: false,
		accessory: ({ placement }) => placement,
		items: [{ value: "home", label: "家", systemIcon: "house" }, items[4]],
	});
	assert.equal(host.find((node) => node.tag === "native").props.view, "tabBar");
	scroll(25);
	assert.equal(all("ruvo-bottom-compact").length, 1);
	assert.match(host.dump(all("ruvo-bottom-label")[0]), /家/);
	assert.equal(all("ruvo-bottom-accessory")[0]?.props["data-glass"], "regular");
	press(0);
	assert.equal(host.find((node) => node.tag === "native").props.view, "tabBar");
	show({ appearance: "standard" });
	assert.equal(labels().length, 4);
});

test("iOS にはガラスが通る前に通常と選択用の絵柄を渡し、選択は変えない", () => {
	engine.hostInfo = { name: "ios", native: ["tabBar"] };
	const chosen: string[] = [];

	render(jsx(BottomTab.View, {
		appearance: "glass", value: "home", onChange: (value: string) => chosen.push(value),
		children: [
			jsx(BottomTab.Item, { name: "home", icon: "home", selectedIcon: "home-on" }),
			jsx(BottomTab.Item, { name: "hidden", hidden: true, activeIcon: "skip" }),
			jsx(BottomTab.Item, { name: "books", icon: "book", options: { activeIcon: "book-on" } }),
			jsx(BottomTab.Item, {
				name: "likes", icon: ({ selected }: { selected: boolean }) => selected ? "full" : "empty",
			}),
			jsx(BottomTab.Item, { name: "search", role: "search", activeIcon: "search-on" }),
		],
	}));

	const bar = host.find((node) => node.tag === "native");
	const data = JSON.parse(String(bar.props.data));

	assert.equal(data.props.selected, "home");
	assert.deepEqual(bar.children.map((slot) => slot.children[0]?.props.src), [
		"home", "home-on", "book", "book-on", "empty", "full", undefined, "search-on",
	]);
	assert.deepEqual(chosen, []);
});

test("Ruvo のガラスは未選択で押せる項目だけに押下用の絵柄を用意する", () => {
	const tabs = [
		{ ...items[0], icon: "house", activeIcon: "house-on" },
		{ ...items[1], icon: "book", activeIcon: "book-on" },
		{ ...items[3], icon: "lock", activeIcon: "lock-on" },
	];

	show({ items: tabs, appearance: "glass", native: false });
	assert.deepEqual(all("ruvo-bottom-preview").map((icon) => icon.props.src), ["book-on"]);
	assert.deepEqual(all("ruvo-bottom-resting").map((icon) => icon.props.src), ["book"]);
	assert.equal(all("ruvo-bottom-tab")[1]!.props["aria-selected"], false);
	show({ items: tabs, appearance: "standard" });
	assert.equal(all("ruvo-bottom-preview").length, 0);
	show({ items: tabs, appearance: "glass", layout: "side" });
	assert.equal(all("ruvo-bottom-preview").length, 0);
});

test("自作のバーには表示中の項目と対応する操作を渡す", () => {
	const chosen: string[] = [];

	show({
		...compact, accessory: "操作", onChange: (value) => chosen.push(value),
		renderBar: (items, states) => items.map((item, index) => jsx("button", {
			class: "custom", "aria-selected": states[index]!.selected,
			onPress: states[index]!.press, children: item.label,
		})),
	});
	assert.equal(all("custom").length, 4);
	scroll(20);
	assert.equal(all("custom").length, 2);
	assert.equal(all("custom")[0]?.props["aria-selected"], true);
	host.emit(all("custom")[1]!.id, "press");
	assert.deepEqual(chosen, ["search"]);
	assert.equal(all("custom").length, 4);
});

test("Router の再押下は縮小時には展開し、次の押下で履歴の先頭へ戻る", () => {
	const Page = () => jsx(ScrollView, { class: "feed" });

	render(jsx(BottomTab.View, {
		...compact,
		children: [
			jsx(BottomTab.Item, { name: "/", title: "先頭" }),
			jsx(BottomTab.Item, { name: "/books", title: "本棚" }),
			jsx(Router, {
				children: ["/", "/books", "/details"].map((path) => jsx(Screen, { path, component: Page })),
			}),
		],
	}));
	router.push("/details");
	scroll(12);
	assert.deepEqual(labels(), ["先頭"]);
	press(0);
	assert.equal(router.current, "/details");
	assert.deepEqual(labels(), ["先頭", "本棚"]);
	press(0);
	assert.equal(router.current, "/");
});
