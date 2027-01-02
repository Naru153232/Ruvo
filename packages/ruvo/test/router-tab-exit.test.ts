// Router が持つタブも、以前の画面を一枚だけ CSS の退場が終わるまで残す。
import assert from "node:assert/strict";
import { afterEach, test } from "node:test";
import { installMockHost } from "./mock-host.ts";
import type { MockNode } from "./mock-host.ts";
import type { Route } from "ruvo/router";

const host = installMockHost();
const { BottomTab, Tab, render } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { Router, Screen, router } = await import("ruvo/router");
const info = { name: "linux", motionEnd: true };

(globalThis as any).__ruvo.hostInfo = info;

afterEach(() => {
	render(null);
	info.motionEnd = true;
	host.emit(0, "viewport", { reducedMotion: false });
});

/** 履歴の更新が描画に反映されるまで待つ。 */
const drawn = () => new Promise((resolve) => setTimeout(resolve, 0));

/** 表示中かどうかを内容からも区別する。 */
function Page({ path, active }: Route) {
	return jsx("text", { children: (active ? "+" : "-") + path });
}

/** 内容のない項目と、タブごとに履歴を持つ Router を組み合わせる。 */
function show(group: typeof Tab | typeof BottomTab = Tab): void {
	render(jsx(group.View, {
		children: [
			jsx(group.Item, { name: "/", title: "ホーム" }),
			jsx(group.Item, { name: "/notes", title: "ノート" }),
			jsx(Router, {
				history: false,
				children: ["/", "/notes", "/detail"].map((path) => jsx(Screen, {
					path, component: Page, animation: "zoom", animationDuration: 400,
				})),
			}),
		],
	}));
}

/** タブバーの見出しを押す。 */
function press(label: string): void {
	const tab = host.find((node) => node.props.role === "tab" && node.props["aria-label"] === label);

	host.emit(tab.id, "press");
}

/** 履歴の画面だけを取得する。 */
function screens(): MockNode[] {
	return host.find((node) => node.props.class === "ruvo-router").children;
}

/** 直前に見ていた画面だけが退場し、操作できる画面は一枚のままかを調べる。 */
function leaving(): MockNode {
	const pages = screens();
	const exits = pages.filter((node) => String(node.props.class).includes("ruvo-tab-leaving"));

	assert.equal(pages.filter((node) => !node.props["aria-hidden"]).length, 1);
	assert.equal(exits.length, 1);
	return exits[0]!;
}

for (const [name, group] of [["Tab", Tab], ["BottomTab", BottomTab]] as const) {
	test(`${name} と Router は CSS の終わりまで前の画面の状態を保つ`, async () => {
		show(group);
		assert.equal(screens().length, 1);
		assert.doesNotMatch(host.dump(), /role=tabpanel|ruvo-tab-leaving/);
		router.push("/detail");
		await drawn();
		const detail = screens()[1]!;

		press("ノート");
		await drawn();
		assert.equal(router.current, "/notes");
		assert.equal(router.canGoBack, false);
		const old = leaving();

		assert.equal(old.id, detail.id);
		assert.equal(old.props.class, "ruvo-screen ruvo-tab-pane ruvo-tab-leaving");
		assert.doesNotMatch(String(old.props.style), /display:|animation/);
		assert.equal(old.props["aria-hidden"], true);
		assert.equal(old.props.pointerEvents, "none");
		assert.equal(old.props.ruvoBack, undefined);
		assert.match(host.dump(old), /-\/detail/);
		assert.equal(old.props.onMotionEnd, true);
		host.emit(old.id, "motionend", { token: old.props["data-ruvo-motion-end"] });
		await drawn();
		assert.match(String(old.props.style), /display: none/);
		assert.doesNotMatch(host.dump(), /ruvo-tab-leaving/);

		press("ホーム");
		await drawn();
		assert.equal(router.current, "/detail");
		assert.equal(screens()[1]!.id, detail.id);
		assert.equal(detail.props["aria-hidden"], undefined);
		assert.equal(detail.props.pointerEvents, undefined);
		press("ホーム");
		await drawn();
		assert.equal(router.current, "/");
		assert.doesNotMatch(host.dump(), /ruvo-tab-leaving/);
		assert.match(host.dump(), /ruvo-screen-zoom ruvo-transition ruvo-leaving/);
	});
}

test("開始パスへの push と連続選択で前の通知を新しい退場に使わない", async () => {
	show();
	router.push("/notes");
	await drawn();
	const first = leaving().props["data-ruvo-motion-end"];

	assert.equal(router.tab, "/notes");
	router.select("/");
	await drawn();
	router.select("/notes");
	await drawn();
	const old = leaving();
	const next = old.props["data-ruvo-motion-end"];

	assert.notEqual(next, first);
	host.emit(old.id, "motionend", { token: first });
	await drawn();
	assert.equal(leaving().props["data-ruvo-motion-end"], next);
	host.emit(old.id, "motionend", { token: next });
	await drawn();
	assert.doesNotMatch(host.dump(), /ruvo-tab-leaving/);
});

test("動きの軽減で退場を中断し、通知できない環境でも待たない", async () => {
	show();
	router.select("/notes");
	await drawn();
	leaving();
	host.emit(0, "viewport", { reducedMotion: true });
	await drawn();
	assert.doesNotMatch(host.dump(), /ruvo-tab-leaving/);
	router.select("/");
	await drawn();
	assert.match(String(screens()[1]!.props.style), /display: none/);
	host.emit(0, "viewport", { reducedMotion: false });
	info.motionEnd = false;
	router.select("/notes");
	await drawn();
	assert.doesNotMatch(host.dump(), /ruvo-tab-leaving|data-ruvo-motion-end/);
});

test("履歴復元でタブの順が変わっても、前の画面を二重に作らない", async () => {
	show();
	router.select("/notes");
	await drawn();
	const saved = router.snapshot();
	const previous = screens()[1]!;

	assert.ok(router.restore({ ...saved, tabs: [...saved.tabs].reverse() }));
	await drawn();
	assert.equal(router.tab, "/");
	assert.equal(screens().length, 2);
	assert.equal(leaving().id, previous.id);
	router.replace("/detail");
	await drawn();
	assert.doesNotMatch(host.dump(), /ruvo-tab-leaving/);
});
