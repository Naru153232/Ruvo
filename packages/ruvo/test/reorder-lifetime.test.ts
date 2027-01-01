// 仮想化した並べ替えで、操作中に調べる範囲と行の操作を保持する期間を確かめる。
import assert from "node:assert/strict";
import { beforeEach, test } from "node:test";
import { queryObjects } from "node:v8";
import type { Engine } from "ruvo/runtime";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as typeof globalThis & { __ruvo: Engine }).__ruvo;
const commit = engine.commit.bind(engine);

// 入れ物の位置を問い合わせる命令には答えず、自動スクロールは始めない。
engine.commit = (ops) => commit(ops.filter(([op]) => op !== "command"));

const { ReorderableList, render, state } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { PanResponder } = await import("ruvo/pan-responder");

beforeEach(() => render(null));

/** 最初の行のつまみを見つける。 */
function firstGrip(): number {
	return host.find((node) => node.props.class === "ruvo-reorder-grip").id;
}

/** つまみを動かす。 */
function finger(id: number, phase: string, y: number): void {
	host.emit(id, "pointer" + phase, {
		pointerId: 1, pointerType: "mouse", x: 16, y, offsetX: 16, offsetY: 20, pressure: 0.5,
	});
}

test("指の移動だけでは全行のキーを取り直さず、親が差し替えたら同じ行の新しい番号で動かす", () => {
	const data = Array.from({ length: 1000 }, (_, index) => index);
	const moves: number[][] = [];
	let reads = 0;

	/** 同じ件数で親の行が入れ替わる場合も確かめる。 */
	function draw(rows: number[]): void {
		render(jsx(ReorderableList<number>, {
			data: rows, height: 300,
			keyExtractor: (n: number) => { reads++; return n; },
			renderItem: (n: number) => String(n),
			onMove: (from: number, to: number) => moves.push([from, to]),
		}));
	}

	draw(data);
	const id = firstGrip();

	reads = 0;
	finger(id, "down", 20);
	for (let y = 32; y <= 110; y += 6) {
		finger(id, "move", y);
	}

	assert.ok(reads < data.length);
	draw([1, 0, ...data.slice(2)]);
	finger(id, "up", 110);
	assert.deepEqual(moves, [[1, 3]]);
});

test("同じ props でもキーの計算で読む state が変われば行を入れ替える", async () => {
	const prefix = state("a");

	render(jsx(ReorderableList<number>, {
		data: [0, 1, 2], height: 300,
		keyExtractor: (n: number) => prefix.value + n,
		renderItem: (n: number) => String(n),
		onMove: () => {},
	}));

	for (const value of ["b", "c"]) {
		const old = firstGrip();

		prefix.value = value;
		await new Promise((resolve) => setImmediate(resolve));
		assert.notEqual(firstGrip(), old);
	}
});

test("仮想一覧から外れた行の操作を手放し、戻った行で再び動かせる", (context) => {
	const responder = context.mock.method(PanResponder, "create");
	const moves: number[][] = [];
	render(jsx(ReorderableList<number>, {
		data: Array.from({ length: 1000 }, (_, index) => index),
		height: 300,
		keyExtractor: (n: number) => n,
		renderItem: (n: number) => String(n),
		onMove: (from: number, to: number) => moves.push([from, to]),
	}));

	const original = firstGrip();

	host.emit(host.root!.id, "scroll", { left: 0, top: 22000 });
	const created = responder.mock.callCount();

	host.emit(host.root!.id, "scroll", { left: 0, top: 0 });
	const current = firstGrip();

	assert.notEqual(current, original);
	assert.ok(responder.mock.callCount() > created);
	finger(current, "down", 20);
	finger(current, "move", 65);
	finger(current, "up", 65);
	assert.deepEqual(moves, [[0, 1]]);
});

test("同じキーで内容を更新しながら進んでも、行の操作が古い配列を保持しない", async () => {
	// 画面外の末尾にだけ置く。古い配列が残っていれば、その数だけこの値も残る。
	class Tail {
		id = 99;
	}

	/** 更新ごとに別の行が1つずつ画面内に入るようにする。 */
	function draw(index: number): void {
		const data = Array.from({ length: 99 }, (_, id) => ({ id }));

		data.push(new Tail());
		render(jsx(ReorderableList<{ id: number }>, {
			data,
			height: 300,
			keyExtractor: (item: { id: number }) => item.id,
			renderItem: (item: { id: number }) => String(item.id),
			onMove: () => {},
		}));
		host.emit(host.root!.id, "scroll", { left: 0, top: index * 44 });
	}

	for (let index = 0; index < 20; index++) {
		draw(index);
	}

	/** 描画直後の一時的な参照を回収し、別のターンでも残る値を数える。 */
	async function retained(): Promise<number> {
		await new Promise((resolve) => setImmediate(resolve));
		queryObjects(Tail);
		await new Promise((resolve) => setImmediate(resolve));

		return queryObjects(Tail, { format: "count" });
	}

	assert.equal(await retained(), 1);
	render(null);
	assert.equal(await retained(), 0);
});
