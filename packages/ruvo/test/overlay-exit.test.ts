// 親が閉じるタイミングで値を消しても、表示中だった文字が退場の最後まで残ることを確認する。
import assert from "node:assert/strict";
import { test } from "node:test";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { BottomSheet, Dialog, Drawer, Modal, Sheet, Text, View, render } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { clock } = await import("ruvo/timer");

host.emit(0, "viewport", { width: 400, height: 800 });

for (const [name, Panel] of Object.entries({ Drawer, Modal, Dialog, Sheet, BottomSheet })) {
	test(name + " の退場中は直前の中身を保ち、再表示で取り替える", (t) => {
		const timers = new Map<number, () => void>();
		let next = 0;
		let closed = 0;

		t.mock.method(clock, "setTimeout", (run: () => void) => {
			timers.set(++next, run);
			return next;
		});
		t.mock.method(clock, "clearTimeout", (id: number) => timers.delete(id));

		/** 表示中の名前で内容と表示状態を同時に変える。 */
		function show(label: string): void {
			render(jsx(Panel, {
				visible: label !== "",
				onDismiss: () => { closed++; },
				children: jsx(View, { children: jsx(Text, { children: label }) }),
			}));
		}

		show("初期表示");
		show("更新後");
		assert.match(host.dump(), /更新後/);
		show("");
		assert.match(host.dump(), /更新後/);
		assert.equal(closed, 0);
		assert.equal(timers.size, 1);
		show("再表示");
		assert.doesNotMatch(host.dump(), /更新後/);
		assert.equal(timers.size, 0);
		show("");
		assert.match(host.dump(), /再表示/);
		for (const run of [...timers.values()]) {
			run();
		}
		assert.doesNotMatch(host.dump(), /再表示/);
		assert.equal(closed, 1);
		render(null);
	});
}
