/**
 * Canvas が命令をそのまま Engine に渡すことと、Web の描画がパスとグラデーションを
 * Canvas 2D の正しい呼び出しに変えることを確かめる。画素と、Engine の命令の検証は扱わない。
 *
 * 実行: node --experimental-strip-types scripts/verify-canvas.ts
 */
import assert from "node:assert/strict";
import { installMockHost } from "../packages/ruvo/test/mock-host.ts";

type Call = [name: string, ...values: unknown[]];

const host = installMockHost();
const { Canvas, render } = await import("../packages/ruvo/src/index.ts");
const { jsx } = await import("../packages/ruvo/src/jsx-runtime.ts");

// SDK から Engine へ渡す内容。
const commands = [
	{ type: "path", d: "M0 0 Q5 10 10 0 Z", fillRule: "evenodd", fill: "red" },
	{ type: "polygon", points: [[0, 0], [10, 0], [5, 8]], stroke: "blue", dash: [6, 4], join: "round" },
	{
		type: "circle",
		x: 20,
		y: 20,
		radius: 10,
		fill: {
			type: "radial",
			x: 20,
			y: 20,
			radius: 10,
			stops: [{ offset: 0, color: "#fff" }, { offset: 1, color: "#0000" }],
		},
	},
] as const;

render(jsx(Canvas, { commands, "aria-label": "図形" }));
assert.equal(host.root?.props.role, "img");
assert.deepEqual(JSON.parse(String(host.root?.props.commands)), commands);

/** 呼び出しと、線を引くときの設定を記録する、Canvas 2D の代役を作る。 */
function createContext(calls: Call[], canvas: object): object {
	const values: Record<string, unknown> = { canvas };

	return new Proxy(values, {
		get(target, name) {
			if (typeof name === "symbol" || name in target) {
				return target[String(name)];
			}

			return (...args: unknown[]) => {
				calls.push([name, ...args]);

				if (name === "getTransform") {
					// 描画は位置の項目を書き換えるので、文字列ではなくオブジェクトを返す。
					return { e: 0, f: 0 };
				}

				if (name.startsWith("create")) {
					return { addColorStop: (...stop: unknown[]) => calls.push(["addColorStop", ...stop]) };
				}

				return undefined;
			};
		},
		set(target, name, value) {
			target[String(name)] = value;
			calls.push([`${String(name)}=`, value]);
			return true;
		},
	});
}

/** 記録の中の、指定した名前の呼び出しを返す。 */
function named(calls: readonly Call[], name: string): Call[] {
	return calls.filter((call) => call[0] === name);
}

const main: Call[] = [];
const layer: Call[] = [];
const surface = { width: 100, height: 50, getContext: () => createContext(main, surface) };

Object.assign(globalThis, {
	document: {
		createElement: () => {
			const canvas = { width: 0, height: 0, getContext: () => createContext(layer, canvas) };

			return canvas;
		},
	},
});

const source = new URL("../crates/ruvo-shell-web/web/canvas-renderer.js", import.meta.url);
const { CanvasRenderer } = await import(source.href);
const renderer = new CanvasRenderer(surface);

// 直線、2 種類の曲線、閉じる命令。
const path = new Float32Array([0, 1, 2, 1, 3, 4, 2, 5, 6, 7, 8, 3, 1, 2, 3, 4, 5, 6, 4]);

renderer.useColor(0xff0000ff);
renderer.fillPath(path, "evenodd");
assert.deepEqual(main, [
	["beginPath"],
	["moveTo", 1, 2],
	["lineTo", 3, 4],
	["quadraticCurveTo", 5, 6, 7, 8],
	["bezierCurveTo", 1, 2, 3, 4, 5, 6],
	["closePath"],
	["fillStyle=", "#ff0000ff"],
	["fill", "evenodd"],
]);

// 角丸は、角ごとに横と縦の半径を渡す。
main.length = 0;
renderer.fill(new Float32Array([1, 2, 30, 20, 15, 10, 0, 0, 4, 5, 6, 7]), 0xff0000ff);
assert.deepEqual(named(main, "roundRect"), [
	["roundRect", 1, 2, 30, 20, [{ x: 15, y: 10 }, { x: 0, y: 0 }, { x: 4, y: 5 }, { x: 6, y: 7 }]],
]);

// 線の引き方。
main.length = 0;
renderer.strokePath(path, new Float32Array([3, 4, 0, 1, 2]), new Float32Array([6, 4]));
assert.deepEqual(named(main, "lineWidth="), [["lineWidth=", 3]]);
assert.deepEqual(named(main, "lineCap="), [["lineCap=", "round"]]);
assert.deepEqual(named(main, "lineJoin="), [["lineJoin=", "bevel"]]);
assert.deepEqual(named(main, "setLineDash"), [["setLineDash", [6, 4]]]);
assert.equal(named(main, "stroke").length, 1);

// 円形のグラデーションは、塗り方だけを楕円に変形する。
main.length = 0;
renderer.useGradient(true, new Float32Array([10, 20, 30, 40]), new Float32Array([0, 1]), new Uint32Array([0xffffffff, 0]));
renderer.fillPath(path, "nonzero");
assert.deepEqual(named(main, "addColorStop"), [
	["addColorStop", 0, "#ffffffff"],
	["addColorStop", 1, "#00000000"],
]);
assert.deepEqual(named(main, "transform"), [["transform", 30, 0, 0, 40, 10, 20]]);
assert(
	main.findIndex((call) => call[0] === "transform") > main.findIndex((call) => call[0] === "closePath"),
	"パスを作った後に変形する",
);

// 線の太さが変わらないよう、変形なしで線を引いてから色を付ける。
main.length = 0;
renderer.strokePath(path, new Float32Array([3, 4, 0, 0, 0]), new Float32Array());
assert.equal(named(main, "stroke").length, 0);
assert.equal(named(main, "drawImage").length, 1);

const stroke = layer.findIndex((call) => call[0] === "stroke");
const tint = layer.findIndex((call) => call[0] === "globalCompositeOperation=" && call[1] === "source-in");

assert(stroke >= 0 && stroke < tint, "線を引いてから色を付ける");
assert(layer.findIndex((call) => call[0] === "transform") > tint, "線には変形を掛けない");

console.log("Canvas を確認しました。");
