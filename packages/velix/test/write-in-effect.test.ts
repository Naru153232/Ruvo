// 書き込みの関数を effect の中で呼んでも、書き込む先の状態を購読しないことを確認する。
import assert from "node:assert/strict";
import { test } from "node:test";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
let frames: ((ms: number) => void)[] = [];
let time = 0;

Object.defineProperty(globalThis, "performance", { value: { now: () => time }, configurable: true });
Object.assign(globalThis, {
	/** フレームは手で進める。 */
	requestAnimationFrame(callback: (ms: number) => void): number {
		return frames.push(callback);
	},
	/** このテストでは予約は一件だけ。 */
	cancelAnimationFrame(): void {
		frames = [];
	},
});

const { render, state, effect, useEffect, useReducer } = await import("velix");
const { jsx } = await import("velix/jsx-runtime");
const { animate } = await import("velix/animation");
const { showToast, confirmDialog } = await import("velix/feedback");
const { createForm } = await import("velix/form");
const { router, Router, Screen } = await import("velix/router");
const { createSignal, createEffect, untrack } = await import("velix/solid");
const { createResource } = await import("velix/suspense");

/** effect の中で `work` を呼び、実行した回数を返す。 */
function runs(work: () => void): () => number {
	let count = 0;

	effect(() => {
		count++;
		work();
	});

	return () => count;
}

test("showToast と confirmDialog は呼び出し元の effect を繰り返さない", () => {
	const toast = runs(() => showToast("保存しました"));
	const dialog = runs(() => void confirmDialog({ title: "消しますか" }));

	showToast("別の通知");
	assert.equal(toast(), 1);
	assert.equal(dialog(), 1);
});

test("form の書き込みは呼び出し元の effect を繰り返さない", () => {
	const form = createForm({ initial: { name: "" }, validate: () => ({}) });
	const set = runs(() => form.set("name", "a"));
	const validate = runs(() => void form.validate());
	const reset = runs(() => form.reset());
	const submit = runs(() => void form.submit());

	form.set("name", "b");
	assert.deepEqual([set(), validate(), reset(), submit()], [1, 1, 1, 1]);
});

test("router の操作は呼び出し元の effect を繰り返さない", () => {
	const Page = () => jsx("view", {});

	render(jsx(Router, {
		children: [jsx(Screen, { path: "/", component: Page }), jsx(Screen, { path: "/b", component: Page })],
	}));

	const push = runs(() => router.push("/b"));

	assert.equal(push(), 1);
	assert.equal(router.snapshot().tabs[0]!.stack.length, 2);

	const back = runs(() => void router.back());

	assert.equal(back(), 1);

	const replace = runs(() => router.replace("/b"));

	assert.equal(replace(), 1);
});

test("velix/solid の setter と untrack は状態を購読しない", () => {
	const [count, setCount] = createSignal(0);
	let updates = 0;
	let sets = 0;

	createEffect(() => {
		updates++;
		setCount((value) => value + 1);
		untrack(count);
	});
	createEffect(() => {
		sets++;
		setCount(5);
	});
	setCount(9);

	assert.deepEqual([updates, sets, count()], [1, 1, 9]);
});

test("animate は呼び出し元の effect で始め直さない", () => {
	const x = state(0);
	const open = state(false);
	const count = runs(() => void animate(x, open.value ? 1 : 0, { duration: 160 }));
	let steps = 0;

	open.value = true;

	while (x.value !== 1 && steps < 100) {
		time += 16;
		const callbacks = frames;

		frames = [];
		callbacks.forEach((callback) => callback(time));
		steps++;
	}

	assert.equal(steps, 10);
	assert.equal(count(), 2);
});

test("resource の reload は呼び出し元の effect を繰り返さない", async () => {
	const resource = createResource(async (key: number) => key);

	resource.preload(1);
	await new Promise((resolve) => setImmediate(resolve));
	const count = runs(() => resource.reload(1));

	await new Promise((resolve) => setImmediate(resolve));
	assert.equal(count(), 1);
});

test("useReducer の dispatch は同じ関数で、最新の reducer と init を使う", () => {
	const seen = new Set<unknown>();
	const step = state(1);
	let send = (_action: number): void => {};
	let value = 0;

	render(jsx(() => {
		const by = step.value;
		const [total, dispatch] = useReducer((sum: number, action: number) => sum + action * by, 2, (n) => n * 10);

		value = total;
		send = dispatch;
		seen.add(dispatch);
		useEffect(() => dispatch(1), [dispatch]);

		return jsx("view", {});
	}, {}));

	step.value = 100;
	send(1);

	assert.equal(value, 121);
	assert.equal(seen.size, 1);
});
