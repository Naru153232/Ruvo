// 要素を外した後、破棄した描画と遅れて来た計測の応答が利用者の処理を保持しないことを調べる。
import assert from "node:assert/strict";
import { beforeEach, test } from "node:test";
import type { ElementHandle } from "ruvo/jsx-runtime";
import type { Engine } from "ruvo/runtime";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as typeof globalThis & { __ruvo: Engine }).__ruvo;
const commit = engine.commit.bind(engine);
const sent: Array<{ id: number; token: number }> = [];

/** 計測には明示的に答える。ほかの変更は画面の代役に渡す。 */
engine.commit = (ops) => {
	for (const [, id, name, token] of ops) {
		if (name === "measure") {
			sent.push({ id: id as number, token: token as number });
		}
	}

	commit(ops.filter(([op]) => op !== "command"));
};

const { render, state, VirtualList } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { runtime } = await import("ruvo/runtime");

/** 初めはどの要素にも付いていない参照。 */
function ref(): { current: ElementHandle | null } {
	return { current: null };
}

/** 画面の位置を指定して、指定の依頼だけに答える。 */
function respond({ id, token }: { id: number; token: number }, pageX = 10): void {
	host.emit(id, "measured", { token, x: 0, y: 0, width: 20, height: 30, pageX, pageY: 40 });
}

beforeEach(() => {
	render(null);
	sent.length = 0;
});

test("計測と取り外しを同じ処理で 1,000 回繰り返しても待機も参照も残らない", () => {
	const target = ref();
	const show = state(true);
	let count = 0;

	render(() => show.value ? jsx("view", {
		ref: target,
		onPress: () => {
			target.current!.measure(() => { count++; });
			target.current!.measureInWindow(() => { count++; });
			show.value = false;
		},
	}) : null);

	for (let i = 0; i < 1_000; i++) {
		const old = target.current!;

		host.emit(host.root!.id, "click");
		old.measure(() => { count++; });
		assert.equal(target.current, null);
		assert.equal(runtime.measuring?.size, 0);
		assert.equal(runtime.refs?.size, 0);
		sent.splice(0).forEach((request) => respond(request));
		show.value = true;
	}

	assert.equal(count, 0);
	assert.equal(host.count(), 1);
});

test("要素と計測番号を照合し、重複した応答と古い参照への応答を無視する", () => {
	const a = ref();
	const b = ref();
	const calls: number[] = [];

	render(jsx("view", { ref: a }));
	a.current!.measureInWindow((x) => calls.push(x));
	const first = sent.shift()!;

	respond({ id: first.id + 1, token: first.token });
	assert.equal(runtime.measuring?.size, 1);
	respond(first);
	respond(first);
	a.current!.measureInWindow((x) => calls.push(x));
	render(jsx("view", { ref: b }));
	assert.equal(runtime.measuring?.size, 0);
	respond(sent.shift()!);
	assert.deepEqual(calls, [10]);
});

test("相対位置を測る途中でどちらの要素を外しても残りの操作をしない", () => {
	const a = ref();
	const b = ref();
	const calls: number[] = [];

	/** 同じ親に対象と基準を並べる。 */
	function draw(first = true, second = true): void {
		render(jsx("view", { children: [
			first && jsx("view", { ref: a }), second && jsx("view", { ref: b }),
		] }));
	}

	draw();
	a.current!.measureLayout(b.current!, (x) => calls.push(x));
	draw(false);
	assert.equal(runtime.measuring?.size, 0);
	respond(sent.shift()!);
	assert.equal(sent.length, 0);
	draw();
	a.current!.measureLayout(b.current!, (x) => calls.push(x));
	respond(sent.shift()!);
	draw(true, false);
	assert.equal(runtime.measuring?.size, 0);
	respond(sent.shift()!);
	draw();
	a.current!.measureLayout(b.current!, (x) => calls.push(x));
	respond(sent.shift()!, 2);
	respond(sent.shift()!, 15);
	assert.equal(runtime.measuring?.size, 0);
	assert.deepEqual(calls, [13]);
});

test("描画失敗と送信失敗では、その処理で増えた予約だけを取り消す", () => {
	const target = ref();
	let count = 0;

	render(jsx("view", { ref: target }));
	target.current!.measure(() => { count++; });
	assert.throws(() => render(() => {
		target.current!.measure(() => { count++; });
		throw new Error("描画中止");
	}), /描画中止/);
	assert.equal(sent.length, 1);
	assert.equal(runtime.measuring?.size, 1);

	const saved = engine.commit;

	try {
		engine.commit = () => { throw new Error("送信失敗"); };
		assert.throws(() => target.current!.measure(() => { count++; }), /送信失敗/);
	} finally {
		engine.commit = saved;
	}

	assert.equal(runtime.measuring?.size, 1);
	respond(sent.shift()!);
	assert.equal(count, 1);
	assert.equal(runtime.measuring?.size, 0);
});

test("操作を加えた一覧の参照を基準にしても、対象を外すと待機を解放する", () => {
	const target = ref();
	const list = ref();
	const visible = state(true);
	let count = 0;

	render(() => jsx("view", { children: [
		visible.value && jsx("view", { ref: target }),
		jsx(VirtualList, { ref: list, data: [], itemSize: 50, height: 100, renderItem: () => null }),
	] }));
	target.current!.measureLayout(list.current!, () => { count++; });
	assert.equal(runtime.measuring?.size, 1);
	visible.value = false;
	assert.equal(runtime.measuring?.size, 0);
	respond(sent.shift()!);
	assert.equal(count, 0);
	assert.equal(sent.length, 0);
});

test("同じ一覧に新しい参照を付けたら、元の参照からの計測は受け取らない", () => {
	const first = ref();
	const second = ref();
	let count = 0;

	/** 内側の要素は同じ位置に保ったまま、外部の参照だけを変える。 */
	function draw(target: typeof first): void {
		render(jsx(VirtualList, {
			ref: target, data: [], itemSize: 50, height: 100, renderItem: () => null,
		}));
	}

	draw(first);
	const old = first.current!;

	old.measure(() => { count++; });
	draw(second);
	assert.equal(first.current, null);
	assert.equal(runtime.measuring?.size, 0);
	old.measure(() => { count++; });
	second.current!.measure(() => { count++; });
	assert.equal(sent.length, 2);
	sent.forEach((request) => respond(request));
	assert.equal(count, 1);
});

test("モジュールの破棄はその評価で追加された計測だけを解放する", () => {
	const target = ref();
	const dispose: Array<() => void> = [];
	let count = 0;

	render(jsx("view", { ref: target }));
	target.current!.measure(() => { count++; });
	engine.onDispose = (stop) => { dispose.push(stop); };

	try {
		target.current!.measure(() => { count++; });
	} finally {
		delete engine.onDispose;
	}

	dispose.forEach((stop) => stop());
	assert.equal(runtime.measuring?.size, 1);
	sent.forEach((request) => respond(request));
	assert.equal(count, 1);
	assert.equal(runtime.measuring?.size, 0);
});
