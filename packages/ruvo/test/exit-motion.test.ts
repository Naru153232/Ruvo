// 終了を通知できるホストでは CSS の動きが終わるまで部品を残し、通知がなければ時間で打ち切る。
import assert from "node:assert/strict";
import { test } from "node:test";
import type { TestContext } from "node:test";
import { installMockHost } from "./mock-host.ts";
import type { MockNode } from "./mock-host.ts";

const host = installMockHost();
const { Animated, Dialog, render } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { EXIT_LIMIT, clock } = await import("ruvo/timer");

(globalThis as any).__ruvo.hostInfo = { name: "linux", motionEnd: true };

/** 予約した時間切れを手で進められるようにする。 */
function timers(t: TestContext): Map<number, { run: () => void; delay: number }> {
	const waiting = new Map<number, { run: () => void; delay: number }>();
	let next = 0;

	t.mock.method(clock, "setTimeout", (run: () => void, delay: number) => {
		waiting.set(++next, { run, delay });
		return next;
	});
	t.mock.method(clock, "clearTimeout", (id: number) => waiting.delete(id));

	return waiting;
}

/** 終了の通知を依頼した番号を返す。 */
function requested(node: MockNode): number {
	assert.equal(node.props.onMotionEnd, true);

	return node.props["data-ruvo-motion-end"] as number;
}

test("退場は終了の通知まで残し、開き直した後の古い通知は無視する", (t) => {
	const waiting = timers(t);
	let dismissed = 0;

	/** 表示状態だけを変える。 */
	function show(visible: boolean): void {
		render(jsx(Dialog, { visible, onDismiss: () => { dismissed++; }, children: "内容" }));
	}

	show(true);
	assert.equal(host.root!.props["data-ruvo-motion-end"], undefined);
	show(false);

	const first = requested(host.root!);

	assert.deepEqual([...waiting.values()].map((item) => item.delay), [150 + EXIT_LIMIT]);
	show(true);
	assert.equal(host.root!.props["data-ruvo-motion-end"], undefined);
	assert.equal(waiting.size, 0);
	show(false);

	const second = requested(host.root!);

	assert.notEqual(second, first);
	host.emit(host.root!.id, "motionend", { token: first });
	assert.notEqual(host.root, null);
	host.emit(host.root!.id, "motionend", { token: second });
	assert.deepEqual(host.root?.children, []);
	assert.equal(dismissed, 1);
	assert.equal(waiting.size, 0);
	render(null);
});

test("通知が来ない退場は時間切れで取り除く", (t) => {
	const waiting = timers(t);
	let dismissed = 0;

	/** 表示状態だけを変える。 */
	function show(visible: boolean): void {
		render(jsx(Animated, { visible, onDismiss: () => { dismissed++; }, children: "内容" }));
	}

	show(true);
	show(false);
	assert.match(host.dump(), /内容/);

	for (const item of [...waiting.values()]) {
		item.run();
	}

	assert.doesNotMatch(host.dump(), /内容/);
	assert.equal(dismissed, 1);
	render(null);
});
