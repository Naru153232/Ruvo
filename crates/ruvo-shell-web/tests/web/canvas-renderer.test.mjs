// 背景と角丸の描画命令と、前の画面の処理が中断されたときの復旧を確かめる。
import assert from "node:assert/strict";
import { test } from "node:test";
import { CanvasRenderer } from "../../web/canvas-renderer.js";

/** 描画先の初期化と、塗りつぶしやパスに渡る値を記録する。 */
function screen() {
	const calls = [];
	const context = {
		/** 初期化した画面から記録し直す。 */
		reset() {
			calls.length = 0;
		},
		/** 背景の色と範囲を記録する。 */
		fillRect(...rect) {
			calls.push([this.fillStyle, ...rect]);
		},
		/** 背景を塗り終えた時点の倍率を記録する。 */
		setTransform(...matrix) {
			calls.push(matrix);
		},
		/** 直角の四角形を記録する。 */
		rect(...args) {
			calls.push(["rect", ...args]);
		},
		/** 角ごとの半径もそのまま記録する。 */
		roundRect(...args) {
			calls.push(["roundRect", ...args]);
		},
	};
	const renderer = new CanvasRenderer({ width: 640, height: 480, getContext: () => context });

	return { renderer, context, calls };
}

/** Wasm から負の整数で届く色でも、末尾の不透明度だけで下塗りの要否が決まる。 */
test("不透明のときだけ白の下塗りを省き、半透明と透明では残す", () => {
	const { renderer, calls } = screen();
	const area = [0, 0, 640, 480];
	const matrix = [2, 0, 0, 2, 0, 0];

	renderer.begin(2, 0xf4f6faff | 0);
	assert.deepEqual(calls, [["#f4f6faff", ...area], matrix]);

	for (const alpha of [0xfe, 0x00]) {
		renderer.begin(2, 0xf4f6fa00 | alpha);
		const color = alpha ? "#f4f6fafe" : "#f4f6fa00";

		assert.deepEqual(calls, [["#fff", ...area], [color, ...area], matrix]);
	}
});

/** 最後の縦半径だけ異なる場合も、共通半径の円として扱わない。 */
test("直角と共通半径は数値だけで描き、異なる半径は左上から時計回りに渡す", () => {
	const { renderer, calls } = screen();
	const rect = [1.5, -2, 50, 30];
	const shape = Float32Array.of(...rect, 0, 0, 0, 0, 0, 0, 0, 0);

	renderer.addShape(shape);
	shape.fill(2.5, 4);
	renderer.addShape(shape);
	shape[11] = 0;
	renderer.addShape(shape);
	shape.set([0, 1, 2, 3, 4, 5, 6, 7], 4);
	renderer.addShape(shape);

	assert.deepEqual(calls, [
		["rect", ...rect],
		["roundRect", ...rect, 2.5],
		["roundRect", ...rect, [
			{ x: 2.5, y: 2.5 }, { x: 2.5, y: 2.5 }, { x: 2.5, y: 2.5 }, { x: 2.5, y: 0 },
		]],
		["roundRect", ...rect, [
			{ x: 0, y: 1 }, { x: 2, y: 3 }, { x: 4, y: 5 }, { x: 6, y: 7 },
		]],
	]);
});

/** 途中で閉じなかった中間面の参照を捨て、元の画面から始め直す。 */
test("描画を中断しても最初の描画先に戻り、4つの配列を空にして再利用する", () => {
	const { renderer, context } = screen();
	const { parents, clips, filters, projections } = renderer;

	parents.push(context, {});
	clips.push(null);
	filters.push({ filters: Float32Array.of(0, 2), margin: 6 });
	projections.push(new Float32Array(16));
	renderer.context = {};
	renderer.begin(1, 0);

	assert.equal(renderer.context, context);

	for (const [name, stack] of Object.entries({ parents, clips, filters, projections })) {
		assert.equal(renderer[name], stack);
		assert.equal(stack.length, 0);
	}
});
