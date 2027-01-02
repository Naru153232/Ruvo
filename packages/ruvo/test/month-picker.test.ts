// 年月の欄が、OS の選択画面と Ruvo の回す一覧を使い分けることを調べる。
import assert from "node:assert/strict";
import { test } from "node:test";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as any).__ruvo;
const commit = engine.commit.bind(engine);
const requests: { id: number; kind: string; moment: Record<string, unknown> }[] = [];

/** OS の選択画面を開く依頼だけを取り出す。 */
engine.commit = (ops: any[][]): void => {
	for (const [op, id, request] of ops) {
		if (op === "dialog") {
			requests.push({ id, ...request });
		}
	}

	commit(ops.filter(([op]) => op !== "dialog"));
};

const { MonthPicker, render } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

test("OS の年月の画面には YYYY-MM の値と範囲を渡す", () => {
	engine.hostInfo = { name: "ios", dialogs: { month: true }, controls: {} };
	render(jsx(MonthPicker, {
		value: "2027-01", minimumDate: "2026-04-10", maximumDate: "2028-03",
	}));
	host.emit(host.find((node) => node.props.class === "ruvo-select-trigger").id, "click", { x: 0, y: 0 });

	assert.equal(requests.at(-1)?.kind, "month");
	assert.deepEqual(requests.at(-1)?.moment, {
		value: "2027-01", min: "2026-04", max: "2028-03", step: undefined,
	});
});
