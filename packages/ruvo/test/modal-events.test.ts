// 背景と戻る操作を、面の種類と再登録の有無にかかわらず一度だけ受け取ることを調べる。
import assert from "node:assert/strict";
import { test } from "node:test";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as any).__ruvo;
const commit = engine.commit.bind(engine);
const calls: any[][] = [];

/** 要素への命令は取り出し、画面の変更だけを代役に渡す。 */
engine.commit = (ops: any[][]) => {
	calls.push(...ops.filter((op) => op[0] === "command"));
	commit(ops.filter((op) => op[0] !== "command"));
};
const { BottomSheet, ContextMenu, Dialog, render, Select, state } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

/** 表示中の面や、それを開く要素を探す。 */
function find(name: string): number {
	return host.find((node) => String(node.props.class).split(" ").includes(name)).id;
}

for (const name of ["BottomSheet", "Select", "Dialog", "ContextMenu"]) {
	test(`${name} は背景、Escape、戻るを背後へ伝えず、閉じてからは重ねて通知しない`, () => {
		const visible = state(true);
		let outside = 0;
		let closed = 0;
		/** 受け取った通知を数えて、面を閉じる。 */
		function onClose(): void {
			closed++;
			visible.value = false;
		}

		/** 背景のさらに外側にも押下とキーの処理を置く。 */
		function app() {
			const child = name === "Select" ? jsx(Select, {
				options: [{ value: "a", label: "A" }], onClose, native: false,
			}) : name === "ContextMenu" ? jsx(ContextMenu, {
				class: "anchor", items: [{ label: "A", onPress: () => {} }], onClose, native: false,
			}) : jsx(name === "Dialog" ? Dialog : BottomSheet, { visible: visible.value, onClose });

			return jsx("view", {
				onPress: () => { outside++; }, onKeyDown: () => { outside++; }, children: child,
			});
		}

		for (const key of ["GoBack", "Escape", "click"]) {
			render(null);
			visible.value = true;
			render(app);

			if (name === "Select") {
				calls.length = 0;
				host.emit(find("ruvo-select-trigger"), "click", { x: 10, y: 10 });

				// 一覧は欄の位置が分かってから開く。
				const [[, target, , token]] = calls.splice(0);

				host.emit(target, "measured", {
					token, x: 10, y: 10, width: 80, height: 30, pageX: 10, pageY: 10,
				});
			} else if (name === "ContextMenu") {
				host.emit(find("anchor"), "contextmenu", { x: 10, y: 10 });
			}

			const id = find("ruvo-overlay");
			const before = closed;

			assert.equal(host.find((node) => node.id === id).props["data-ruvo-modal"], true);
			outside = 0;

			if (key === "click") {
				host.emit(id, "click");
			} else {
				assert.equal(host.emit(id, "keydown", { key }), true);
			}

			host.emit(id, "click");
			host.emit(id, "keydown", { key: "Escape" });
			assert.throws(() => host.find((node) => node.props["data-ruvo-modal"] === true),
				/node not found/);
			assert.equal(closed, before + 1);
			assert.equal(outside, 0);
		}

		render(null);
	});
}
