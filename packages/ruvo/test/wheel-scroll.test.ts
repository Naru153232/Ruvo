// 親のスクロール中に OS の輪と代替表示が入れ替わっても、前の停止通知で選択を戻さない。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { BottomTabs, render, WheelPicker, useState } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const engine = (globalThis as any).__ruvo;
const commit = engine.commit.bind(engine);
const commands: unknown[][] = [];

/** 描画を代役に渡し、スクロール命令を別に記録する。 */
engine.commit = (ops: unknown[][]) => {
	commands.push(...ops.filter((op) => op[0] === "command"));
	commit(ops.filter((op) => op[0] !== "command"));
};

/** Windows などでホイールを回しても、画面全体はスクロールしていない。 */
test("a fallback wheel cannot minimize the enclosing tab bar", () => {
	engine.hostInfo = { name: "windows" };
	render(jsx(BottomTabs, {
		value: "home", items: [{ value: "home", label: "家" }],
		minimizeBehavior: "onScrollDown", minimizeStyle: "hide",
		children: jsx(WheelPicker, { value: "b", options: ["a", "b", "c"] }),
	}));
	const wheel = host.find((node) => String(node.props.class).includes("ruvo-wheel-list"));

	host.emit(wheel.id, "scroll", { left: 0, top: 32 });
	assert.match(host.dump(), /ruvo-bottom-bar/);
	render(jsx("view", {}));
});

/** 代替表示で移動した後に OS の輪で別の行を選ぶ。 */
test("a pending fallback scroll cannot undo the native wheel selection", async () => {
	const chosen: string[] = [];
	/** 選択値をそのまま受け取る画面。 */
	const App = () => {
		const [value, setValue] = useState("a");

		return jsx(WheelPicker, {
			value, options: ["a", "b", "c"],
			onChange: (next: string) => {
				chosen.push(next);
				setValue(next);
			},
		});
	};

	engine.hostInfo = { controls: { wheel: { width: 0, height: 216, options: [] } } };
	render(jsx(App, {}));
	const wheel = host.root!;
	const list = wheel.children.find((node) => String(node.props.class).includes("ruvo-wheel-list"))!;

	host.emit(list.id, "scroll", { left: 0, top: 32 });
	host.emit(wheel.id, "control", { phase: "change", value: 2 });
	await new Promise((resolve) => setTimeout(resolve, 210));
	assert.deepEqual(chosen, ["c"]);
	assert.equal(wheel.props["aria-valuetext"], "c");
	assert.deepEqual(commands.at(-1), ["command", list.id, "scrollTo", null, 64, true]);
	commands.length = 0;
	host.emit(list.id, "scroll", { left: 0, top: 64 });
	await new Promise((resolve) => setTimeout(resolve, 210));
	assert.deepEqual(commands, []);
	assert.deepEqual(chosen, ["c"]);
});

/** アプリからの選択変更は、代替表示が待っていた古い行より優先する。 */
test("an external selection cancels a stale wheel settle without disabling later input", async () => {
	const chosen: string[] = [];
	let change: (next: string) => void = () => {};
	/** アプリが選択を受け取らなければ、指定した行へ戻す画面。 */
	const App = () => {
		const [value, set] = useState("a");

		change = set;
		return jsx(WheelPicker, {
			native: false, value, options: ["a", "b", "c"],
			onChange: (next: string) => chosen.push(next),
		});
	};

	render(jsx(App, {}));
	const list = host.root!.children.find((node) => String(node.props.class).includes("ruvo-wheel-list"))!;

	host.emit(list.id, "scroll", { left: 0, top: 32 });
	change("c");
	await new Promise((resolve) => setTimeout(resolve, 210));
	assert.deepEqual(chosen, []);
	commands.length = 0;
	host.emit(list.id, "scroll", { left: 0, top: 32 });
	await new Promise((resolve) => setTimeout(resolve, 210));
	assert.deepEqual(chosen, ["b"]);
	assert.deepEqual(commands, [["command", list.id, "scrollTo", null, 64, true]]);
});
