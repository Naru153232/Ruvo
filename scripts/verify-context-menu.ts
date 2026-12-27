/**
 * ContextMenu が、右クリックの通知で開き、項目、背景、Escape で閉じることを確かめる。
 * 使い方: node --experimental-strip-types scripts/verify-context-menu.ts
 */
import assert from "node:assert/strict";
import { installMockHost } from "../packages/ruvo/test/mock-host.ts";
import type { MockNode } from "../packages/ruvo/test/mock-host.ts";

const host = installMockHost();
const { ContextMenu, render } = await import("../packages/ruvo/src/index.ts");
const { jsx } = await import("../packages/ruvo/src/jsx-runtime.ts");

const chosen: string[] = [];

/** クラスを持つ要素を返す。なければ undefined。 */
function findByClass(name: string, node: MockNode | null = host.root): MockNode | undefined {
	if (!node) {
		return undefined;
	}

	if (String(node.props.class ?? "").split(" ").includes(name)) {
		return node;
	}

	return node.children.map((child) => findByClass(name, child)).find(Boolean);
}

/** メニューを開き、表示したことを確かめる。 */
function open(): MockNode {
	assert(host.root);
	assert(host.emit(host.root.id, "contextmenu", { x: 10, y: 20 }), "操作を使ったと伝える");

	const overlay = findByClass("ruvo-menu-overlay");

	assert(overlay, "メニューが開く");
	return overlay;
}

/** 閉じたことを確かめる。 */
function assertClosed(): void {
	const overlay = findByClass("ruvo-menu-overlay");

	// 閉じる動きの間は残るので、閉じ始めていればよい。
	assert(!overlay || String(overlay.props.class).includes("ruvo-leaving"), "メニューが閉じる");
}

const items = [
	{ label: "編集", onPress: () => void chosen.push("edit") },
	{ label: "削除", destructive: true, onPress: () => void chosen.push("remove") },
];

render(jsx(ContextMenu, { items, children: "一覧" }));
assertClosed();

open();
const remove = findByClass("ruvo-menu-destructive");

assert(remove);
host.emit(remove.id, "click", { x: 0, y: 0 });
assert.deepEqual(chosen, ["remove"]);
assertClosed();

host.emit(open().id, "click", { x: 0, y: 0 });
assertClosed();

host.emit(open().id, "keydown", { key: "Escape" });
assertClosed();

console.log("ContextMenu を確認しました。");
