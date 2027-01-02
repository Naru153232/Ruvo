// 画面の構造の部品の動きと境界を検証する。
import assert from "node:assert/strict";
import { test } from "node:test";
import { installMockHost } from "./mock-host.ts";
import type { MockNode } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as any).__ruvo;
const commit = engine.commit.bind(engine);
let calls: unknown[][] = [];

/** 要素への命令は取り出し、画面の変更だけを代役に渡す。 */
engine.commit = (ops: any[][]) => {
	calls.push(...ops.filter((op) => op[0] === "command"));
	commit(ops.filter((op) => op[0] !== "command"));
};

const {
	Chart, DataTable, FormSection, ReorderableList, SplitView, TreeView, ViewThatFits, moveItem,
	render, ScrollView, RefreshView,
} = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { visibleRows } = await import("ruvo/tree-view");
const { sortRows } = await import("ruvo/data-table");
const { fitWidths } = await import("ruvo/split-view");
const { dropIndex, edgeSpeed } = await import("ruvo/reorderable-list");
const { pick } = await import("ruvo/view-that-fits");
const { niceTicks, slices } = await import("ruvo/chart-shapes");

host.emit(0, "viewport", { width: 1000, height: 800 });

/** 描き直しを待つ。 */
const drawn = () => new Promise((resolve) => setTimeout(resolve, 0));

/** クラスを持つ要素を探す。 */
const has = (name: string) => (node: MockNode) =>
	String(node.props.class ?? "").split(" ").includes(name);

/** クラスを持つ要素をすべて返す。 */
function all(name: string, node: MockNode | null = host.root): MockNode[] {
	if (!node) {
		return [];
	}

	return [...(has(name)(node) ? [node] : []), ...node.children.flatMap((child) => all(name, child))];
}

/** 中の文字をつなげる。 */
const textOf = (node: MockNode): string => node.text + node.children.map(textOf).join("");

test("FormSection は入れ子の子も行にして、出さない値を除く", async () => {
	render(jsx(FormSection, { title: "設定", children: ["A", false, [null, "B"]] }));
	await drawn();

	assert.deepEqual(all("ruvo-section-row").map(textOf), ["A", "B"]);
});

test("TreeView は開いた項目だけを並べ、右矢印で開く", async () => {
	const data = [{ id: "a", label: "a", children: [{ id: "b", label: "b" }] }];
	let expanded: string[] = [];

	assert.equal(visibleRows(data, new Set()).length, 1);
	assert.equal(visibleRows(data, new Set(["a"])).length, 2);
	render(jsx(TreeView, { data, onExpandedChange: (next: string[]) => (expanded = next) }));
	await drawn();
	host.emit(all("ruvo-tree-row")[0]!.id, "keydown", { key: "ArrowRight" });
	await drawn();

	const rows = all("ruvo-tree-row");

	assert.deepEqual(expanded, ["a"]);
	assert.equal(rows.length, 2);
	assert.equal(all("ruvo-tree")[0]!.props.role, "tree");
	assert.deepEqual(rows.map((row) => row.props.role), ["treeitem", "treeitem"]);
	assert.deepEqual(rows.map((row) => row.props["aria-level"]), [1, 2]);
});

test("DataTable は見出しで昇順と降順を切り替え、値のない行は後ろに置く", async () => {
	const columns = [{ key: "n", title: "数", sortable: true }];
	const data = [{ n: 2 }, { n: null }, { n: 1 }];
	const down = sortRows(data, columns, { key: "n", direction: "descending" });

	assert.deepEqual(down.map((row) => row.n), [2, 1, null]);
	render(jsx(DataTable, { columns, data, keyExtractor: (_: unknown, index: number) => index }));
	await drawn();

	const head = () => all("ruvo-table-sortable")[0]!.id;
	const shown = () => all("ruvo-table-row").map(textOf);

	host.emit(head(), "click", {});
	await drawn();
	assert.deepEqual(shown(), ["1", "2", ""]);
	host.emit(head(), "click", {});
	await drawn();
	assert.deepEqual(shown(), ["2", "1", ""]);
});

test("DataTable は件数が多いと、一部の行だけを作る", async () => {
	const data = Array.from({ length: 2000 }, (_, id) => ({ id }));

	render(jsx(DataTable, {
		columns: [{ key: "id", title: "番号" }], data, keyExtractor: (row: { id: number }) => row.id,
	}));
	await drawn();

	assert.ok(all("ruvo-table-row").length < 100);
});

test("SplitView は狭いと 1 欄だけを出し、戻ると前の欄を知らせる", async () => {
	const moved: string[] = [];

	render(jsx(SplitView, {
		sidebar: "s", content: "c", detail: "d", column: "detail", breakpoint: 2000,
		onColumnChange: (column: string) => moved.push(column),
	}));
	await drawn();

	assert.equal(all("ruvo-split-pane").length, 1);
	host.emit(all("ruvo-split-back")[0]!.id, "click", {});
	assert.deepEqual(moved, ["content"]);
});

test("fitWidths は残りの欄を残して縮め、入らなければ null", () => {
	const widths = { sidebar: 240, content: 300, inspector: 260 };
	const keys = ["sidebar", "content", "inspector"] as const;
	const fitted = fitWidths(widths, keys, 900)!;

	assert.ok(fitted.sidebar + fitted.content + fitted.inspector <= 660);
	assert.equal(fitWidths(widths, keys, 700), null);
	assert.equal(fitWidths(widths, keys, 1400), widths);
});

test("ReorderableList は矢印キーと Delete キーで知らせる", async () => {
	const moves: number[][] = [];
	const deleted: number[] = [];

	assert.deepEqual(moveItem(["a", "b", "c"], 0, 2), ["b", "c", "a"]);
	assert.equal(dropIndex([40, 40, 40], 0, 70), 2);
	assert.equal(dropIndex([40, 40, 40], 2, -15), 2);
	render(jsx(ReorderableList, {
		data: ["a", "b"],
		keyExtractor: (item: string) => item,
		renderItem: (item: string) => item,
		onMove: (from: number, to: number) => moves.push([from, to]),
		onDelete: (index: number) => deleted.push(index),
	}));
	await drawn();

	const grip = all("ruvo-reorder-grip")[0]!.id;

	host.emit(grip, "keydown", { key: "ArrowUp" });
	host.emit(grip, "keydown", { key: "ArrowDown" });
	host.emit(grip, "keydown", { key: "Delete" });

	assert.deepEqual(moves, [[0, 1]]);
	assert.deepEqual(deleted, [0]);
});

test("ViewThatFits は入る最初の子を選び、どれも入らなければ最後", () => {
	const sizes = { 0: 500, 1: 300 };

	assert.equal(pick({ room: 600, sizes }, 2), 0);
	assert.equal(pick({ room: 400, sizes }, 2), 1);
	assert.equal(pick({ room: 100, sizes }, 3), 2);
});

test("円グラフの境界は中心から外周まで平行で、割合や選択位置を変えない", () => {
	for (const width of [100, 300]) {
		const pieces = slices(width, 160, [2, 3], 2);
		const [first, second] = pieces;
		const points = (index: number) => {
			const { command } = pieces[index]!;

			assert.ok(command.type === "path");
			return command.d.match(/-?\d+(?:\.\d+)?(?:e[+-]?\d+)?/gi)!.map(Number);
		};
		const [tip, , start] = points(0);
		const other = points(1);

		// 12 時の境界は中心側も円周側も左右に 1px ずつ空ける。
		assert.ok(Math.abs(tip! - width / 2 - 1) < 1e-6);
		assert.ok(Math.abs(start! - width / 2 - 1) < 1e-6);
		assert.ok(Math.abs(other[9]! - width / 2 + 1) < 1e-6);
		assert.ok(Math.abs(other[11]! - width / 2 + 1) < 1e-6);
		assert.equal(first!.share, 0.4);
		assert.equal(first!.to, second!.from);
	}

	assert.equal(slices(100, 100, [0, 1, 0], 12)[0]!.command.type, "circle");
	assert.equal(slices(100, 100, [1, 1000], 20).length, 2);
});

test("グラフは 1 件、負の値、空のデータで壊れない", async () => {
	assert.ok(niceTicks(5, 5).length > 1);
	assert.ok(niceTicks(-9, 24)[0]! <= -9);
	assert.deepEqual(niceTicks(0, 0).slice(0, 1), [0]);
	assert.equal(slices(100, 100, [-1, 0, null]).length, 0);
	assert.equal(slices(100, 100, [3]).length, 1);

	for (const type of ["bar", "line", "area", "point", "pie"] as const) {
		for (const values of [[], [5], [-3, null, 4]]) {
			const labels = values.map((_, index) => String(index));

			render(jsx(Chart, { type, labels, series: [{ name: "x", values }] }));
			await drawn();
			host.emit(all("ruvo-chart-plot")[0]!.id, "layout", { x: 0, y: 0, width: 300, height: 220 });
			await drawn();

			assert.equal(all("ruvo-chart-empty").length, values.length === 0 ? 1 : 0, `${type} ${values}`);
		}
	}
});

/** 積まれた `measure` に、指定した位置と大きさで答える。 */
function answer(rect: (id: number) => { pageY: number; height: number }): void {
	for (const [, id, name, token] of calls.splice(0) as [string, number, string, number][]) {
		if (name === "measure") {
			host.emit(id, "measured", { token, pageX: 0, width: 300, x: 0, y: 0, ...rect(id) });
		}
	}
}

test("ReorderableList は端の近くで入れ物を進め、動く行だけを作り直す", async () => {
	const data = Array.from({ length: 40 }, (_, index) => `行${index}`);
	const moves: number[][] = [];
	let made = 0;

	assert.equal(edgeSpeed(200, { top: 0, bottom: 400 }), 0);
	assert.ok(edgeSpeed(390, { top: 0, bottom: 400 }) > 0);
	assert.equal(edgeSpeed(-50, { top: 0, bottom: 400 }), -12);
	render(jsx(ScrollView, {
		children: jsx(ReorderableList, {
			data,
			keyExtractor: (item: string) => item,
			renderItem: (item: string) => {
				made++;
				return item;
			},
			onMove: (from: number, to: number) => moves.push([from, to]),
		}),
	}));
	await drawn();

	const grip = all("ruvo-reorder-grip")[0]!.id;
	const scroller = all("ruvo-scroll-view")[0]!.id;
	/** 指の位置を知らせる。 */
	const finger = (type: string, y: number) => host.emit(grip, `pointer${type}`, {
		pointerId: 1, pointerType: "mouse", x: 0, y, offsetX: 0, offsetY: 0, pressure: 0.5,
	});

	calls = [];
	finger("down", 20);
	await drawn();
	answer((id) => (id === scroller ? { pageY: 0, height: 300 } : { pageY: 0, height: 1760 }));
	made = 0;
	finger("move", 60);
	await drawn();

	// 移り先が変わらない間は、持ち上げた行だけを作る。
	assert.ok(made <= 3, `作った行: ${made}`);
	finger("move", 290);
	await new Promise((resolve) => setTimeout(resolve, 60));

	assert.ok(calls.some((op) => op[1] === scroller && op[2] === "scrollTo"));
	// 進んだ分も、移り先の番号に含める。
	host.emit(scroller, "scroll", { left: 0, top: 200 });
	await new Promise((resolve) => setTimeout(resolve, 40));
	finger("up", 290);
	await drawn();

	assert.equal(moves.length, 1);
	assert.ok(moves[0]![1]! >= 9, String(moves[0]));
	calls = [];
	await new Promise((resolve) => setTimeout(resolve, 40));
	assert.equal(calls.length, 0);
});

test("ReorderableList は末尾を越えて進まず、未反映の移動を離した後に加えない", async (context) => {
	const moves: number[][] = [];

	render(jsx(ScrollView, {
		children: jsx(ReorderableList, {
			data: Array.from({ length: 10 }, (_, i) => i),
			keyExtractor: (item: number) => item,
			renderItem: (item: number) => String(item),
			onMove: (from: number, to: number) => moves.push([from, to]),
		}),
	}));
	await drawn();

	const grip = all("ruvo-reorder-grip")[3]!.id;
	const scroller = all("ruvo-scroll-view")[0]!.id;
	/** 末尾まで残り 4px の位置で指を動かす。 */
	const finger = (type: string, y: number) => host.emit(grip, `pointer${type}`, {
		pointerId: 1, pointerType: "mouse", x: 0, y, offsetX: 0, offsetY: 0, pressure: 0.5,
	});
	/** スクロールを依頼した位置。 */
	const targets = () => calls.filter((op) => op[2] === "scrollTo").map((op) => op[4]);

	host.emit(scroller, "scroll", { left: 0, top: 136 });
	calls = [];
	finger("down", 133);
	await drawn();
	answer((id) => id === scroller ? { pageY: 0, height: 300 } : { pageY: -136, height: 440 });
	context.mock.timers.enable({ apis: ["setTimeout"] });
	finger("move", 287);
	context.mock.timers.tick(16);
	await new Promise((resolve) => setImmediate(resolve));
	assert.deepEqual(targets(), [140]);
	assert.equal(all("ruvo-reorder-lifted")[0]!.props.style, "transform: translateY(158px)");

	// 位置の通知より先に離した。移動は 154px なので 4 行目の半分はまだ越えていない。
	finger("up", 287);
	context.mock.timers.tick(50);
	await new Promise((resolve) => setImmediate(resolve));
	assert.deepEqual(targets(), [140, 136]);
	assert.deepEqual(moves, [[3, 6]]);
});

// 10行で440px、実際に見える高さは300px。指定より縮んでも伸びても残り4pxで止める。
for (const [height, y, to] of [[360, 277, 9], [240, 274, 8]] as const) {
	test(`ReorderableList は指定高${height}pxでも実測した下端で止まり、その位置で確定する`,
		async (context) => {
			const moves: number[][] = [];

			render(jsx(ReorderableList, {
				height,
				data: Array.from({ length: 10 }, (_, i) => i),
				keyExtractor: (item: number) => item,
				renderItem: String,
				onMove: (from: number, to: number) => moves.push([from, to]),
			}, height));
			await drawn();

			const scroller = host.root!.id;
			const grip = all("ruvo-reorder-grip")[5]!.id;
			/** 5番の行の下寄りをつかみ、下端へ引く。 */
			const finger = (type: string, y: number) => host.emit(grip, `pointer${type}`, {
				pointerId: 1, pointerType: "mouse", x: 0, y, offsetX: 0, offsetY: 0, pressure: 0.5,
			});
			/** 一覧に要求したスクロール位置。 */
			const targets = () => calls.filter((op) => op[2] === "scrollTo").map((op) => op[4]);

			host.emit(scroller, "scroll", { left: 0, top: 136 });
			calls = [];
			finger("down", 125);
			await drawn();
			answer(() => ({ pageY: 0, height: 300 }));
			context.mock.timers.enable({ apis: ["setTimeout"] });
			finger("move", y);
			context.mock.timers.tick(16);

			const [top] = targets();

			if (typeof top === "number") {
				host.emit(scroller, "scroll", { left: 0, top });
			}

			context.mock.timers.tick(16);
			finger("up", y);

			// 4pxを加えた156pxなら末尾の半分（154px）を越え、153pxなら越えない。
			assert.deepEqual({ targets: targets(), moves }, { targets: [140], moves: [[5, to]] });
		});
}

test("ReorderableList は描画に合わせて進み、離した後の予約を取り消す", async () => {
	const frames = new Set<(time: number) => void>();
	/** Engine と同じく、処理中の次回予約は次の描画に回す。 */
	const paint = (time: number) => {
		for (const callback of [...frames]) {
			frames.delete(callback);
			callback(time);
		}
	};
	/** 次の描画までに離されたら予約を取り消す。 */
	engine.beforeFrame = (callback: (time: number) => void) => {
		frames.add(callback);
		return () => frames.delete(callback);
	};

	try {
		render(jsx(ScrollView, {
			children: jsx(ReorderableList, {
				data: Array.from({ length: 20 }, (_, i) => i),
				keyExtractor: (item: number) => item,
				renderItem: String,
				onMove: () => {},
			}),
		}));
		await drawn();

		const grip = all("ruvo-reorder-grip")[0]!.id;
		const scroller = all("ruvo-scroll-view")[0]!.id;
		/** 下の端へ向けて動かす。 */
		const finger = (type: string, y: number) => host.emit(grip, `pointer${type}`, {
			pointerId: 1, pointerType: "mouse", x: 0, y, offsetX: 0, offsetY: 0, pressure: 0.5,
		});
		/** これまでに要求されたスクロール位置。 */
		const targets = () => calls.filter((op) => op[2] === "scrollTo").map((op) => op[4]);

		host.emit(scroller, "scroll", { left: 0, top: 0 });
		calls = [];
		finger("down", 20);
		await drawn();
		answer((id) => id === scroller ? { pageY: 0, height: 300 } : { pageY: 0, height: 880 });
		finger("move", 290);
		assert.deepEqual(targets(), []);
		paint(16);
		host.emit(scroller, "scroll", { left: 0, top: 10 });
		paint(16);
		paint(16);
		assert.deepEqual(targets(), [10]);
		paint(24);
		host.emit(scroller, "scroll", { left: 0, top: 15 });
		assert.deepEqual(targets(), [10, 15]);
		// 2.5px ずつ進むときも、整数で伝えつつ合計は 5px にする。
		paint(28);
		host.emit(scroller, "scroll", { left: 0, top: 18 });
		paint(32);
		host.emit(scroller, "scroll", { left: 0, top: 20 });
		assert.deepEqual(targets(), [10, 15, 18, 20]);
		assert.equal(frames.size, 1);
		finger("up", 290);
		assert.equal(frames.size, 0);
		paint(48);
		assert.deepEqual(targets(), [10, 15, 18, 20]);
	} finally {
		delete engine.beforeFrame;
	}
});

test("ReorderableList は height を指定すると、一部の行だけを作る", async () => {
	render(jsx(ReorderableList, {
		data: Array.from({ length: 2000 }, (_, index) => index),
		keyExtractor: (item: number) => item,
		renderItem: (item: number) => String(item),
		onMove: () => {},
		height: 300,
	}));
	await drawn();

	assert.ok(all("ruvo-reorder-row").length < 40);
});

test("DataTable は render の列があると、行の中の選ぶボタンと中のボタンを分ける", async () => {
	const selected: unknown[] = [];

	render(jsx(DataTable, {
		columns: [
			{ key: "name", title: "名前" },
			{ key: "edit", title: "操作", render: () => jsx("button", { children: "編集" }) },
		],
		data: [{ name: "りんご" }],
		keyExtractor: (row: { name: string }) => row.name,
		onSelectionChange: (next: unknown[]) => selected.push(...next),
	}));
	await drawn();

	const row = all("ruvo-table-row")[0]!;
	const select = all("ruvo-table-select")[0]!;

	assert.equal(row.props.role, undefined);
	assert.equal(select.props["aria-label"], "名前 りんご");
	host.emit(select.id, "click", {});
	assert.deepEqual(selected, ["りんご"]);
});

/** 一覧を `200px` まで進めた後、`before` の通知を挟んで行を下の端へ引き、進んだ先を返す。 */
async function autoscroll(before: () => void): Promise<number> {
	const grip = all("ruvo-reorder-grip")[0]!.id;
	const scroller = all("ruvo-scroll-view")[0]!.id;
	const finger = (type: string, y: number) => host.emit(grip, `pointer${type}`, {
		pointerId: 1, pointerType: "mouse", x: 0, y, offsetX: 0, offsetY: 0, pressure: 0.5,
	});

	host.emit(scroller, "scroll", { left: 0, top: 200 });
	before();
	calls = [];
	finger("down", 20);
	await drawn();
	answer((id) => (id === scroller ? { pageY: 0, height: 300 } : { pageY: -200, height: 1760 }));
	finger("move", 290);
	await new Promise((resolve) => setTimeout(resolve, 40));

	const to = calls.find((op) => op[1] === scroller && op[2] === "scrollTo")?.[4] as number;

	finger("cancel", 290);
	await drawn();

	return to;
}

const reorder = () => jsx(ReorderableList, {
	data: Array.from({ length: 40 }, (_, index) => index),
	keyExtractor: (item: number) => item,
	renderItem: (item: number) => String(item),
	onMove: () => {},
});

test("中の横スクロールは、外側の ScrollView の位置を変えない", async () => {
	render(jsx("text", { children: "" }));
	render(jsx(ScrollView, {
		children: [
			jsx(ScrollView, { horizontal: true, class: "carousel", children: "横" }),
			reorder(),
		],
	}));
	await drawn();

	const to = await autoscroll(() => {
		host.emit(all("carousel")[0]!.id, "scroll", { left: 50, top: 0 });
	});

	assert.ok(to > 200, String(to));
});

test("RefreshView の中の並べ替えも、端の近くで先へ進む", async () => {
	render(jsx("text", { children: "" }));
	render(jsx(RefreshView, { refreshing: false, onRefresh: () => {}, children: reorder() }));
	await drawn();

	const to = await autoscroll(() => {});

	assert.ok(to > 200, String(to));
});

/** 40px の行を並べ、指の操作と、値の差し替えを返す。 */
async function reorderable(first: string[], pointerType: "mouse" | "touch" = "mouse") {
	const moves: number[][] = [];
	const draw = async (data: string[], disabled = false) => {
		render(jsx(ReorderableList, {
			data, disabled,
			keyExtractor: (item: string) => item,
			renderItem: (item: string) => item,
			onMove: (from: number, to: number) => moves.push([from, to]),
		}));
		await drawn();
	};

	render(jsx("text", { children: "" }));
	await draw(first);

	for (const row of all("ruvo-reorder-row")) {
		host.emit(row.id, "layout", { x: 0, y: 0, width: 300, height: 40 });
	}

	const send = (id: number, type: string, y: number, pointerId = 1) => host.emit(id, `pointer${type}`, {
		pointerId, pointerType, x: 0, y, offsetX: 0, offsetY: 0, pressure: 0.5,
	});

	return { moves, draw, send };
}

test("ReorderableList は離した位置と各行の高さで決め、並びが変わった行だけをつなぐ", async () => {
	const { moves, draw, send } = await reorderable(["a", "b", "c", "d"]);
	const grip = all("ruvo-reorder-grip")[1]!.id;
	const rows = all("ruvo-reorder-row");

	for (const [index, height] of [30, 72, 48, 40].entries()) {
		host.emit(rows[index]!.id, "layout", { x: 0, y: 0, width: 300, height });
	}

	send(grip, "down", 65);
	send(grip, "move", 90);
	await drawn();
	// 最後の move は c の半分、離した瞬間には d の半分も越えている。
	send(grip, "up", 135);
	assert.deepEqual(moves, [[1, 3]]);
	await draw(["a", "c", "d", "b"]);

	assert.equal(all("ruvo-reorder-lifted").length, 0);
	assert.deepEqual(
		all("ruvo-reorder-row").map((row) => row.id),
		[0, 2, 3, 1].map((i) => rows[i]!.id),
	);
	assert.deepEqual(rows.map((row) => row.props.ruvoReorder), [undefined, true, true, true]);
	assert.ok(rows.every((row) => row.props.style === undefined));
	await draw(["a", "c", "d", "b"]);
	assert.ok(rows.every((row) => row.props.ruvoReorder === undefined));
});

test("ReorderableList は長押しした位置を基準に、初回の移動と離した位置を数える", async () => {
	const { moves, send } = await reorderable(["a", "b", "c", "d"]);
	const row = all("ruvo-reorder-row")[1]!.id;

	send(row, "down", 60);
	host.emit(row, "longpress", { x: 0, y: 62 });
	send(row, "move", 99);
	await drawn();
	const lifted = all("ruvo-reorder-lifted")[0]!;

	assert.equal(lifted.id, row);
	assert.equal(lifted.props.style, "transform: translateY(37px)");
	send(row, "up", 127);
	assert.deepEqual(moves, [[1, 3]]);
});

test("ReorderableList は長押し後に移動の通知がなくても離した位置で確定する", async () => {
	for (const [end, to] of [[41, 0], [123, 3]] as const) {
		const { moves, send } = await reorderable(["a", "b", "c", "d"], "touch");
		const row = all("ruvo-reorder-row")[1]!.id;

		send(row, "down", 60);
		host.emit(row, "longpress", { x: 0, y: 62 });
		send(row, "up", end);
		assert.deepEqual(moves, [[1, to]]);
	}
});

test("ReorderableList は長押しだけのときや取り消したときには並べ替えない", async () => {
	const { moves, send } = await reorderable(["a", "b", "c"], "touch");
	const row = all("ruvo-reorder-row")[1]!.id;

	// 長押しが成立する前に離した指の位置は、並べ替えには使わない。
	send(row, "down", 60);
	send(row, "up", 110);
	assert.deepEqual(moves, []);

	for (const [type, end] of [["up", 62], ["up", 82], ["cancel", 110]] as const) {
		send(row, "down", 60);
		host.emit(row, "longpress", { x: 0, y: 62 });
		send(row, type, end);
		await drawn();
		assert.deepEqual(moves, []);
		assert.equal(all("ruvo-reorder-lifted").length, 0);
		assert.ok(all("ruvo-reorder-row").every((item) => item.props.style === undefined));
	}
});

test("ReorderableList は長押しした行から別の指を離しても確定しない", async () => {
	const { moves, send } = await reorderable(["a", "b", "c"], "touch");
	const row = all("ruvo-reorder-row")[1]!.id;

	send(row, "down", 60);
	host.emit(row, "longpress", { x: 0, y: 60, pointerId: 1 });
	send(row, "down", 70, 2);
	send(row, "up", 110, 2);
	send(row, "down", 70, 3);
	send(row, "cancel", 110, 3);
	await drawn();
	assert.deepEqual(moves, []);
	assert.equal(all("ruvo-reorder-lifted").length, 1);
	send(row, "up", 20);
	assert.deepEqual(moves, [[1, 0]]);
});

test("ReorderableList は後から触れた指でも、先に長押しが成立した指の移動だけを数える", async () => {
	const { moves, send } = await reorderable(["a", "b", "c"], "touch");
	const row = all("ruvo-reorder-row")[1]!.id;

	send(row, "down", 60);
	send(row, "down", 70, 2);
	host.emit(row, "longpress", { x: 0, y: 70, pointerId: 2 });
	send(row, "move", 110);
	send(row, "up", 110);
	await drawn();
	assert.deepEqual(moves, []);
	assert.equal(all("ruvo-reorder-lifted")[0]!.props.style, "transform: translateY(0px)");
	send(row, "up", 30, 2);
	assert.deepEqual(moves, [[1, 0]]);
});

test("ReorderableList は移動中も長押しした指だけを追い、ほかの指が残っていても確定する", async () => {
	const { moves, send } = await reorderable(["a", "b", "c", "d"], "touch");
	const row = all("ruvo-reorder-row")[1]!.id;
	const other = all("ruvo-reorder-row")[3]!.id;

	send(row, "down", 60);
	host.emit(row, "longpress", { x: 0, y: 60, pointerId: 1 });
	send(row, "move", 95);
	send(other, "down", 140, 2);
	send(other, "move", 20, 2);
	await drawn();
	assert.equal(all("ruvo-reorder-lifted")[0]!.props.style, "transform: translateY(35px)");
	send(row, "move", 110);
	send(other, "up", 25, 2);
	await drawn();
	assert.deepEqual(moves, []);
	assert.equal(all("ruvo-reorder-lifted")[0]!.props.style, "transform: translateY(50px)");

	send(other, "down", 140, 3);
	send(row, "up", 125);
	assert.deepEqual(moves, [[1, 3]]);
	send(other, "up", 20, 3);
	assert.deepEqual(moves, [[1, 3]]);
});

test("ReorderableList は別の指が取り消されても続け、長押しした指の取り消しでは戻す", async () => {
	const { moves, send } = await reorderable(["a", "b", "c"], "touch");
	const row = all("ruvo-reorder-row")[1]!.id;

	for (const end of ["cancel", "up"]) {
		send(row, "down", 60);
		host.emit(row, "longpress", { x: 0, y: 60, pointerId: 1 });
		send(row, "move", 100);
		send(row, "down", 70, 2);
		send(row, "cancel", 70, 2);
		await drawn();
		assert.equal(all("ruvo-reorder-lifted")[0]!.props.style, "transform: translateY(40px)");

		if (end === "cancel") {
			send(row, "move", 30);
			await drawn();
			assert.equal(all("ruvo-reorder-lifted")[0]!.props.style, "transform: translateY(-30px)");
		}

		send(row, end, 20);
		await drawn();
		assert.equal(all("ruvo-reorder-lifted").length, 0);
		assert.deepEqual(moves, end === "cancel" ? [] : [[1, 0]]);
	}
});

test("ReorderableList は親が後で並べ替えても先に元へ戻さない", async (context) => {
	const { moves, draw, send } = await reorderable(["a", "b", "c"]);
	const grip = all("ruvo-reorder-grip")[2]!.id;
	const rows = all("ruvo-reorder-row");

	context.mock.timers.enable({ apis: ["setTimeout"] });
	send(grip, "down", 100);
	send(grip, "move", 30);
	send(grip, "up", 30);
	await new Promise((resolve) => setImmediate(resolve));
	context.mock.timers.tick(120);

	assert.deepEqual(moves, [[2, 0]]);
	assert.equal(all("ruvo-reorder-lifted").length, 0);
	assert.equal(rows[2]!.props.style, "transform: translateY(-70px)");
	assert.equal(rows[1]!.props.style, "transform: translateY(40px)");

	const accepted = draw(["c", "a", "b"]);

	context.mock.timers.tick(1);
	await accepted;
	assert.ok(rows.every((row) => row.props.ruvoReorder === true));
	assert.ok(rows.every((row) => row.props.style === undefined));
});

test("ReorderableList は親が並びを変えなければ戻り、その後の変更と混ぜない", async (context) => {
	const { moves, draw, send } = await reorderable(["a", "b", "c"]);
	const grip = all("ruvo-reorder-grip")[0]!.id;
	const rows = all("ruvo-reorder-row");

	context.mock.timers.enable({ apis: ["setTimeout"] });
	send(grip, "down", 20);
	send(grip, "move", 65);
	send(grip, "up", 65);
	await new Promise((resolve) => setImmediate(resolve));
	context.mock.timers.tick(200);
	await new Promise((resolve) => setImmediate(resolve));

	assert.deepEqual(moves, [[0, 1]]);
	assert.ok(rows.every((row) => row.props.style === undefined));

	const later = draw(["b", "a", "c"]);

	context.mock.timers.tick(1);
	await later;
	assert.ok(rows.every((row) => row.props.ruvoReorder === undefined));
});

test("ReorderableList は取り消しと動きの軽減で親の反映を待たない", async () => {
	const { moves, send } = await reorderable(["a", "b", "c"]);
	const grip = all("ruvo-reorder-grip")[0]!.id;
	const rows = all("ruvo-reorder-row");

	send(grip, "down", 20);
	send(grip, "move", 80);
	send(grip, "cancel", 80);
	await drawn();
	assert.deepEqual(moves, []);
	assert.ok(rows.every((row) => row.props.style === undefined));

	host.emit(0, "viewport", { width: 1000, height: 800, reducedMotion: true });

	try {
		send(grip, "down", 20);
		send(grip, "move", 65);
		send(grip, "up", 65);
		await drawn();
		assert.deepEqual(moves, [[0, 1]]);
		assert.ok(rows.every((row) => row.props.style === undefined));
	} finally {
		host.emit(0, "viewport", { width: 1000, height: 800, reducedMotion: false });
	}

	// 後から設定を戻しても、拒否された移動を再び表示しない。
	await drawn();
	assert.ok(rows.every((row) => row.props.style === undefined));
});

test("ReorderableList は引いている間に項目が増減しても、引いた行を動かす", async () => {
	const { moves, draw, send } = await reorderable(["a", "b", "c", "d"]);
	const grip = all("ruvo-reorder-grip")[2]!.id;

	send(grip, "down", 100);
	send(grip, "move", 135);
	await drawn();
	await draw(["b", "c", "d"]);
	send(grip, "up", 135);
	await drawn();
	assert.deepEqual(moves, [[1, 2]]);
});

test("ReorderableList は引いた行が消えるか無効になると、引くのをやめる", async () => {
	const { moves, draw, send } = await reorderable(["a", "b", "c"]);
	let grip = all("ruvo-reorder-grip")[0]!.id;

	send(grip, "down", 20);
	send(grip, "move", 70);
	await drawn();
	await draw(["a", "b", "c"], true);
	assert.equal(all("ruvo-reorder-lifted").length, 0);
	send(grip, "up", 70);
	await draw(["a", "b", "c"]);
	grip = all("ruvo-reorder-grip")[0]!.id;
	send(grip, "down", 20);
	send(grip, "move", 70);
	await drawn();
	await draw(["b", "c"]);
	await draw(["a", "b", "c"]);
	assert.equal(all("ruvo-reorder-lifted").length, 0);
	assert.deepEqual(moves, []);
});

test("ReorderableList は別の指がほかの行に触れても、引き続ける", async () => {
	const { moves, send } = await reorderable(["a", "b", "c"]);
	const grip = all("ruvo-reorder-grip")[0]!.id;
	const other = all("ruvo-reorder-row")[2]!.id;

	send(grip, "down", 20);
	send(grip, "move", 70);
	await drawn();
	send(other, "down", 100, 2);
	host.emit(other, "longpress", {});
	send(other, "up", 100, 2);
	await drawn();
	assert.deepEqual(moves, []);
	assert.equal(all("ruvo-reorder-lifted").length, 1);
	send(grip, "up", 70);
	await drawn();
	assert.deepEqual(moves, [[0, 1]]);
});

/** 40px ずつの 4 行のうち、2 行目のつまみを最初の指で押す。 */
async function gripTouches() {
	const { moves, send } = await reorderable(["a", "b", "c", "d"], "touch");
	const grip = all("ruvo-reorder-grip")[1]!.id;
	const other = all("ruvo-reorder-row")[3]!.id;

	send(grip, "down", 60);
	return { moves, send, grip, other };
}

test("ReorderableList のつまみは別の指だけが動いてもずれず、確定しない", async () => {
	const { moves, send, grip, other } = await gripTouches();

	send(other, "down", 140, 2);
	send(other, "move", 60, 2);
	await drawn();

	const style = all("ruvo-reorder-lifted")[0]?.props.style;

	send(grip, "up", 60);
	send(other, "up", 60, 2);
	assert.deepEqual({ style, moves }, { style: "transform: translateY(0px)", moves: [] });
});

test("ReorderableList のつまみを離した位置で一度だけ確定し、残った指を待たない", async () => {
	const { moves, send, grip, other } = await gripTouches();

	send(grip, "move", 95);
	send(other, "down", 140, 2);
	send(grip, "up", 125);

	const released = moves.slice();

	send(other, "up", 140, 2);
	assert.deepEqual(released, [[1, 3]]);
	assert.deepEqual(moves, released);
});

test("ReorderableList のつまみは別の指を取り消しても引き続けられる", async () => {
	const { moves, send, grip, other } = await gripTouches();

	send(grip, "move", 95);
	send(other, "down", 140, 2);
	send(other, "cancel", 140, 2);
	send(grip, "move", 110);
	await drawn();

	const style = all("ruvo-reorder-lifted")[0]?.props.style;

	send(grip, "up", 110);
	assert.deepEqual({ style, moves }, { style: "transform: translateY(50px)", moves: [[1, 2]] });
});

test("ReorderableList のつまみは指の重心だけが端に入っても自動スクロールしない", async (context) => {
	render(jsx(ScrollView, { children: reorder() }));
	await drawn();

	const grip = all("ruvo-reorder-grip")[4]!.id;
	const other = all("ruvo-reorder-row")[6]!.id;
	const scroller = all("ruvo-scroll-view")[0]!.id;
	/** 1 本目はつまみ、2 本目は別の行を触る。 */
	const send = (pointerId: number, type: string, y: number) => host.emit(
		pointerId === 1 ? grip : other, `pointer${type}`, { pointerId, pointerType: "touch", x: 0, y },
	);

	calls = [];
	send(1, "down", 210);
	await drawn();
	answer((id) => ({ pageY: 0, height: id === scroller ? 300 : 1760 }));
	context.mock.timers.enable({ apis: ["setTimeout"] });
	send(2, "down", 270);
	send(2, "move", 298);
	context.mock.timers.tick(16);
	await new Promise((resolve) => setImmediate(resolve));
	send(2, "up", 298);
	send(1, "cancel", 210);
	assert.ok(!calls.some((op) => op[2] === "scrollTo"));
});

test("ViewThatFits は子が後から増えても、測り済みの大きさで選ぶ", async () => {
	const draw = async (names: string[]) => {
		render(jsx(ViewThatFits, {
			children: names.map((name) => jsx("text", { children: name }, name)),
		}));
		await drawn();
	};
	const measure = (index: number, width: number) => host.emit(
		all("ruvo-fits-item")[index]!.id, "layout", { x: 0, y: 0, width, height: 20 },
	);
	const shown = () => textOf(all("ruvo-fits-slot")[0]!);

	render(jsx("text", { children: "" }));
	await draw(["wide", "mid"]);
	host.emit(all("ruvo-fits")[0]!.id, "layout", { x: 0, y: 0, width: 250, height: 20 });
	measure(0, 400);
	measure(1, 200);
	await drawn();
	assert.equal(shown(), "mid");
	await draw(["wide", "mid", "small"]);
	// 大きさの変わらない子は、もう一度は知らされない。
	measure(2, 50);
	await drawn();
	assert.equal(shown(), "mid");
});

test("SplitView の境目は、出している欄だけを数えて引いた向きに広げる", async () => {
	const seen: { sidebar: number; content: number }[] = [];
	/** 幅 `total` の画面で、1 本目の境目を `by` だけ引く。 */
	const pull = async (total: number, by: number) => {
		render(jsx("text", { children: "" }));
		render(jsx(SplitView, {
			column: "sidebar", onColumnChange: () => {}, resizable: true, inspectorVisible: false,
			sidebar: "s", content: "c", detail: "d", inspector: "i",
			onWidthsChange: (next: { sidebar: number; content: number }) => seen.push(next),
		}));
		await drawn();
		host.emit(all("ruvo-split")[0]!.id, "layout", { x: 0, y: 0, width: total, height: 400 });
		await drawn();

		const handle = all("ruvo-split-handle")[0]!.id;
		const send = (type: string, x: number, time: number) => host.emit(handle, `pointer${type}`, {
			pointerId: 1, pointerType: "mouse", x, y: 10, offsetX: 0, offsetY: 0, time,
		});

		send("down", 240, 0);
		send("move", 240 + by, 100);
		send("up", 240 + by, 200);
		await drawn();

		return seen.at(-1)!;
	};

	assert.equal((await pull(1000, 100)).sidebar, 340);

	// 縮めて並べている幅から引き始め、残りの欄の幅は残す。
	const fitted = fitWidths(
		{ sidebar: 240, content: 300, inspector: 260 }, ["sidebar", "content"], 720,
	)!;
	const next = await pull(720, 20);

	assert.deepEqual([next.sidebar, next.content], [720 - 240 - fitted.content, fitted.content]);
});
