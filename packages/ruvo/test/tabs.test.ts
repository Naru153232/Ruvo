// Tab と BottomTab の項目の読み取り、切り替え、状態の保持を確認する。
import assert from "node:assert/strict";
import { afterEach, test } from "node:test";
import type { MockNode } from "./mock-host.ts";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render, state, BottomTab, SymbolView, Tab } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { router, Router, Screen } = await import("ruvo/router");

/** 条件に合う要素を木から集める。 */
function find(match: (node: MockNode) => boolean, node: MockNode = host.root!): MockNode[] {
	return [...(match(node) ? [node] : []), ...node.children.flatMap((child) => find(match, child))];
}

const tabs = () => find((node) => node.props.role === "tab");
const panes = () => find((node) => node.props.role === "tabpanel");
const press = (index: number) => host.emit(tabs()[index]!.id, "press");

/** 中の状態が保たれるかを見る部品。 */
function Counter() {
	const count = state(0);

	return jsx("button", { class: "counter", onPress: () => { count.value++; }, children: count.value });
}

/** 押した回数の表示。 */
function counted(): unknown {
	return host.dump(find((node) => node.props.class === "counter")[0]);
}

afterEach(() => {
	render(jsx("view", {}));
});

for (const [kind, group] of [["BottomTab", BottomTab], ["Tab", Tab]] as const) {
	test(`${kind}: 項目を押すと内容が切り替わり、前の状態が残る`, () => {
		const changes: string[] = [];

		render(jsx(group.View, {
			onChange: (next: string) => changes.push(next),
			children: [
				jsx(group.Item, { title: "数える", component: Counter }),
				jsx(group.Item, { name: "b", options: { title: "二つ目", badge: 120 }, children: "中身" }),
				false,
			],
		}));

		assert.deepEqual(tabs().map((node) => node.props["aria-label"]), ["数える", "二つ目 99+"]);
		assert.equal(panes().length, 1);
		host.emit(find((node) => node.props.class === "counter")[0]!.id, "press");

		const before = counted();

		press(1);
		assert.equal(panes().length, 2);
		assert.equal(tabs()[1]!.props["aria-selected"], true);
		press(0);
		assert.equal(counted(), before);
		assert.deepEqual(changes, ["b", "数える"]);
	});
}

test("BottomTab: 内容のないパスの項目は Router のタブになる", () => {
	render(jsx(BottomTab.View, {
		children: [
			jsx(BottomTab.Item, { name: "/", title: "ホーム" }),
			jsx(BottomTab.Item, { name: "/settings", title: "設定" }),
			jsx(Router, {
				children: ["/", "/settings"].map((path) =>
					jsx(Screen, { path, component: () => jsx("text", { children: path }) }),
				),
			}),
		],
	}));

	press(1);
	assert.equal(router.current, "/settings");
	assert.equal(tabs()[1]!.props["aria-selected"], true);
});

test("BottomTab: 入れ子の内側と safeArea={false} は端の余白を入れない", () => {
	const bars = () => find((node) => String(node.props.class).includes("ruvo-bottom-tabs "))
		.map((node) => String(node.props.class).includes("ruvo-bottom-inline"));
	const inner = jsx(BottomTab.View, { children: jsx(BottomTab.Item, { title: "内", children: "中" }) });

	render(jsx(BottomTab.View, { children: jsx(BottomTab.Item, { title: "外", children: inner }) }));
	assert.deepEqual(bars(), [false, true]);

	render(jsx("view", {}));
	render(jsx(BottomTab.View, { safeArea: false, children: jsx(BottomTab.Item, { title: "外" }) }));
	assert.deepEqual(bars(), [true]);
});

test("リンクは表示中のタブに積み、ほかのタブへ移っても残る", () => {
	render(jsx(BottomTab.View, {
		children: [
			jsx(BottomTab.Item, { name: "/", title: "ホーム" }),
			jsx(BottomTab.Item, { name: "/tabs", title: "タブ" }),
			jsx(Router, {
				children: ["/", "/tabs", "/info"].map((path) =>
					jsx(Screen, { path, component: () => jsx("text", { children: path }) }),
				),
			}),
		],
	}));

	router.open("/tabs");
	router.open("/info");
	router.open("/");
	press(1);
	assert.equal(router.current, "/info");
	press(1);
	assert.equal(router.current, "/tabs");
});

test("SymbolView: OS の絵柄がない環境では fallback を出す", () => {
	render(jsx(SymbolView, { name: "house", size: 20, label: "ホーム", fallback: "⌂" }));

	const [symbol] = find((node) => node.props.class === "ruvo-symbol");

	assert.equal(symbol!.props["aria-label"], "ホーム");
	assert.match(host.dump(symbol), /⌂/);
	assert.equal(find((node) => node.tag === "native").length, 0);
});
