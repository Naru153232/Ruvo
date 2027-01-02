// 100 行を超える TreeView で、閉じた枝の見えている行だけを退場の動きの間残すことを調べる。
import assert from "node:assert/strict";
import { afterEach, test } from "node:test";
import { installMockHost } from "./mock-host.ts";
import type { MockNode } from "./mock-host.ts";
import type { TreeNode } from "ruvo/tree-view";

const host = installMockHost();
const { TreeView, render } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

const info = { name: "linux", motionEnd: true };

(globalThis as any).__ruvo.hostInfo = info;
host.emit(0, "viewport", { width: 1000, height: 800 });

afterEach(() => {
	render(null);
	info.motionEnd = true;
	host.emit(0, "viewport", { width: 1000, height: 800, reducedMotion: false });
});

/** 子を持つ枝を作る。 */
function branch(id: string, count: number) {
	return {
		id,
		label: id,
		children: Array.from({ length: count }, (_, i) => ({ id: `${id}${i}`, label: `${id}${i}` })),
	};
}

/** 描き直しを待つ。 */
const drawn = () => new Promise((resolve) => setTimeout(resolve, 0));

/** クラスを持つ要素をすべて返す。 */
function all(name: string, node: MockNode | null = host.root): MockNode[] {
	if (!node) {
		return [];
	}

	const own = String(node.props.class ?? "").split(" ").includes(name) ? [node] : [];

	return [...own, ...node.children.flatMap((child) => all(name, child))];
}

/** 行の名前。 */
const labels = (nodes: MockNode[]) => nodes.map((node) => node.props["aria-label"]);

/** 残している行の終了をすべて知らせる。 */
function finish(rows: MockNode[]): void {
	for (const row of rows) {
		host.emit(row.id, "motionend", { token: row.props["data-ruvo-motion-end"] });
	}
}

/** 開く項目を指定して描く。 */
async function show(data: readonly TreeNode[], expanded: string[]): Promise<void> {
	render(jsx(TreeView, { data, expanded }));
	await drawn();
}

test("閉じた後も 100 行を超える一覧は、見えている行だけを残して動かす", async () => {
	const data = [branch("a", 200), branch("b", 150)];

	await show(data, ["a", "b"]);
	await show(data, ["b"]);

	const leaving = all("ruvo-leaving");

	assert.ok(leaving.length > 0 && leaving.length < 60);
	assert.equal(leaving[0]!.props["aria-label"], "a0");
	assert.equal(leaving[0]!.props["aria-hidden"], true);
	assert.equal(leaving[0]!.props.focusable, false);
	assert.equal(leaving[0]!.props.pointerEvents, "none");
	assert.equal(leaving[0]!.props.onPress, undefined);
	assert.equal(leaving[0]!.props.onKeyDown, undefined);

	finish(leaving.slice(1));
	await drawn();
	assert.equal(all("ruvo-leaving").length, leaving.length);
	finish([leaving[0]!]);
	await drawn();

	assert.equal(all("ruvo-leaving").length, 0);
	assert.equal(all("ruvo-virtual-list").length, 1);
	assert.ok(labels(all("ruvo-tree-row")).includes("b0"));
});

test("閉じると 100 行以下になる一覧は、動きが終わってから作り直す", async () => {
	const data = [branch("a", 200), branch("b", 1)];

	await show(data, ["a"]);
	await show(data, []);

	const leaving = all("ruvo-leaving");

	assert.ok(leaving.length > 0);
	assert.equal(all("ruvo-virtual-list").length, 1);

	finish(leaving);
	await drawn();

	assert.equal(all("ruvo-virtual-list").length, 0);
	assert.deepEqual(labels(all("ruvo-tree-row")), ["a", "b"]);
});

test("開き直すと行を戻し、前の通知は無視する", async () => {
	const data = [branch("a", 200), branch("b", 150)];

	await show(data, ["a", "b"]);
	await show(data, ["b"]);

	const token = all("ruvo-leaving")[0]!.props["data-ruvo-motion-end"];

	await show(data, ["a", "b"]);
	assert.equal(all("ruvo-leaving").length, 0);
	await show(data, ["b"]);

	const leaving = all("ruvo-leaving");

	assert.notEqual(leaving[0]!.props["data-ruvo-motion-end"], token);

	for (const row of leaving) {
		host.emit(row.id, "motionend", { token });
	}

	await drawn();
	assert.equal(all("ruvo-leaving").length, leaving.length);
});

test("枝の途中を表示しているときは、画面外の行を作らずに同じ位置へ残す", async () => {
	const data = [branch("a", 200), branch("b", 150)];

	await show(data, ["a", "b"]);
	host.emit(all("ruvo-virtual-list")[0]!.id, "scroll", { left: 0, top: 3600 });
	await drawn();
	await show(data, ["b"]);

	const leaving = all("ruvo-leaving");

	assert.ok(leaving.length > 0 && leaving.length < 60);
	assert.ok(labels(leaving).includes("a99"));
	assert.ok(!labels(leaving).includes("a0"));

	finish(leaving);
	await drawn();
	assert.equal(all("ruvo-leaving").length, 0);
});

test("101 行から 100 行へ戻るまで、矢印で閉じた行を作り直さない", async () => {
	const data = [branch("a", 1), ...Array.from({ length: 99 }, (_, i) => branch(`b${i}`, 0))];

	render(jsx(TreeView, { data, defaultExpanded: ["a"] }));
	await drawn();
	const [parent, child] = all("ruvo-tree-row");

	host.emit(parent!.id, "keydown", { key: "ArrowLeft" });
	await drawn();
	const leaving = all("ruvo-leaving");

	assert.deepEqual(leaving.map((node) => node.id), [child!.id]);
	assert.equal(all("ruvo-virtual-list").length, 1);
	finish(leaving);
	await drawn();
	assert.equal(all("ruvo-virtual-list").length, 0);
	assert.equal(all("ruvo-tree-row").length, 100);
});

test("親と祖先が画面外でも、閉じた祖先の下の行を退場させる", async () => {
	const data = [
		{ id: "root", label: "root", children: [branch("a", 200)] },
		branch("b", 300),
	];

	await show(data, ["root", "a", "b"]);
	const list = all("ruvo-virtual-list")[0]!;

	host.emit(list.id, "scroll", { left: 0, top: 3600 });
	await drawn();
	const old = all("ruvo-tree-row").find((row) => row.props["aria-label"] === "a98");

	assert.ok(old);
	await show(data, ["a", "b"]);
	assert.ok(all("ruvo-leaving").some((row) => row.id === old.id));
	// 全ての退場行が表示範囲から外れたら、終了通知がなくても取り除く。
	host.emit(list.id, "scroll", { left: 0, top: 7400 });
	await drawn();
	assert.equal(all("ruvo-leaving").length, 0);
	assert.ok(all("ruvo-tree-row").length < 60);
});

test("通常の一覧でも退場し、動きの軽減や終了通知のない環境では残さない", async () => {
	const small = [branch("a", 2)];
	const large = [branch("a", 100)];

	await show(small, ["a"]);
	await show(small, []);
	assert.deepEqual(labels(all("ruvo-leaving")), ["a0", "a1"]);
	host.emit(0, "viewport", { reducedMotion: true });
	await show(large, ["a"]);
	await show(large, []);
	assert.equal(all("ruvo-leaving").length, 0);
	info.motionEnd = false;
	host.emit(0, "viewport", { reducedMotion: false });
	await show(large, ["a"]);
	await show(large, []);
	assert.deepEqual(labels(all("ruvo-tree-row")), ["a"]);
});

test("枝の途中から複数の枝を同時に閉じても、後の枝の行がずれない", async () => {
	const data = [branch("a", 104), branch("b", 4), branch("c", 150)];

	await show(data, ["a", "b", "c"]);
	host.emit(all("ruvo-virtual-list")[0]!.id, "scroll", { left: 0, top: 3600 });
	await drawn();
	const old = all("ruvo-tree-row").find((row) => row.props["aria-label"] === "b0");

	assert.ok(old);
	await show(data, ["c"]);
	const leaving = all("ruvo-leaving");

	assert.ok(labels(leaving).includes("a99"));
	assert.ok(leaving.some((row) => row.id === old.id));
	finish(leaving);
	await drawn();
	assert.equal(all("ruvo-leaving").length, 0);
});
