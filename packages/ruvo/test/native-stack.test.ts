// `createNativeStackNavigator` の移動、引数、見出し、タブの動きの指定を検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { createNativeStackNavigator, navigation } = await import("ruvo/native-stack");
const { useBottomTabView, BottomTab } = await import("ruvo/bottom-tab");

/** 予約した描画を待つ。 */
const wait = (ms = 0) => new Promise((done) => setTimeout(done, ms));

test("Screens open by name with params and go back", async () => {
	const seen: unknown[] = [];
	let renders = 0;
	const Stack = createNativeStackNavigator<{ Home: undefined; Item: { id: string; count: number } }>();
	const Home = () => {
		renders++;
		return jsx("view", {});
	};
	const Item = (props: { route: { params: unknown } }) => {
		seen.push(props.route.params);
		return jsx("view", {});
	};

	render(jsx(Stack.Navigator, {
		history: false,
		screenOptions: { animation: "none" },
		children: [
			jsx(Stack.Screen as never, { name: "Home", component: Home }),
			jsx(Stack.Screen as never, { name: "Item", component: Item, path: "/item/:id" }),
		],
	}));
	navigation.navigate("Item", { id: "a b", count: 2 });
	await wait();
	assert.deepEqual({ ...(seen.at(-1) as object) }, { id: "a b", count: 2 });
	assert.equal(navigation.canGoBack(), true);
	assert.equal(navigation.goBack(), true);
	await wait();
	assert.equal(navigation.canGoBack(), false);
	// 下に残る画面は、移動のたびに作り直さない。
	assert.equal(renders, 1);
});

test("Tab contents animate only when an animation is given", async () => {
	const panes: string[][] = [];
	let select = (_name: string): void => {};
	const Probe = (props: { animation?: "fade" }) => {
		const tabs = useBottomTabView(BottomTab.Item, {
			animation: props.animation,
			children: ["a", "b"].map((name) => jsx(BottomTab.Item, { name, children: name })),
		});

		select = tabs.onChange!;
		panes.push((tabs.children[0] as unknown as { props: { class: string } }[]).map((pane) => pane.props.class));
		return jsx("view", {});
	};

	for (const animation of [undefined, "fade"] as const) {
		render(jsx("view", {}));
		render(jsx(Probe, { animation }));
		select("b");
		await wait();
		assert.deepEqual(panes.at(-1), [
			"ruvo-tab-pane",
			animation ? "ruvo-tab-pane ruvo-screen-fade" : "ruvo-tab-pane",
		]);
	}

	assert.ok(host);
});
