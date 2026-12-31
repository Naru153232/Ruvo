// Canvas 2D の代役で、背景への効果に使う面と画素の範囲、変形の適用順を確かめる。
import assert from "node:assert/strict";
import { test } from "node:test";
import { CanvasRenderer } from "../../web/canvas-renderer.js";

const SWAP = [
	2,
	0, 0, 1, 0, 0,
	0, 1, 0, 0, 0,
	1, 0, 0, 0, 0,
	0, 0, 0, 1, 0,
];

/** 角丸のない四角形を、Wasm から受け取る並びで作る。 */
function rect(x, y, width, height) {
	return Float32Array.of(x, y, width, height, 0, 0, 0, 0, 0, 0, 0, 0);
}

/** 図形の描画は省き、変形と効果だけを記録する。 */
function skip() {}

/** 座標変換の保存と復元だけを行い、画素の読み書きは呼び出された範囲を記録する。 */
class Surface {
	/** 新しい描画対象と記録先を結びつける。 */
	constructor(record, width, height) {
		this.width = width;
		this.height = height;
		this.record = record;
	}

	/** 描画命令を記録する Canvas 2D の代役。 */
	getContext() {
		const { record } = this;
		const stack = [];
		let matrix = { a: 1, b: 0, c: 0, d: 1, e: 0, f: 0 };

		return {
			canvas: this,
			beginPath: skip,
			fillRect: skip,
			clearRect: skip,
			rect: skip,
			moveTo: skip,
			lineTo: skip,
			closePath: skip,
			clip: skip,
			/** 現在の行列を保存する。 */
			save() {
				stack.push(matrix);
			},
			/** 直前の行列に戻す。 */
			restore() {
				matrix = stack.pop();
			},
			/** 呼び出し時の行列を返す。 */
			getTransform() {
				return { ...matrix };
			},
			/** 行列と6つの数値のどちらでも変形を置き換える。 */
			setTransform(a, b, c, d, e, f) {
				matrix = typeof a === "object" ? { ...a } : { a, b, c, d, e, f };
			},
			/** 変形を現在の行列の内側に掛ける。 */
			transform(a, b, c, d, e, f) {
				const m = matrix;

				matrix = {
					a: m.a * a + m.c * b, b: m.b * a + m.d * b,
					c: m.a * c + m.c * d, d: m.b * c + m.d * d,
					e: m.a * e + m.c * f + m.e, f: m.b * e + m.d * f + m.f,
				};
			},
			/** 背景からの切り出しと、元の位置への書き戻しを記録する。 */
			drawImage(_canvas, ...args) {
				record.draws.push(args);
			},
			/** 1画素だけを渡し、色の行列が実際に適用されたかも確かめる。 */
			getImageData(...args) {
				record.reads.push(args);
				return { data: Uint8ClampedArray.of(12, 34, 56, 255) };
			},
			/** 書き戻した位置と変換後の色を記録する。 */
			putImageData(image, x, y) {
				record.writes.push([x, y, ...image.data]);
			},
			/** ぼかしと影の指定を順に記録する。 */
			set filter(value) {
				record.filters.push(value);
			},
		};
	}
}

/** 1画面分の描画器と呼び出し記録を作る。 */
function screen(t, scale = 1) {
	const record = { layers: [], reads: [], writes: [], filters: [], draws: [] };
	const previous = globalThis.document;

	t.after(() => {
		if (previous === undefined) {
			delete globalThis.document;
		} else {
			globalThis.document = previous;
		}
	});

	globalThis.document = {
		/** 中間面の大きさを記録する。 */
		createElement() {
			const layer = new Surface(record, 0, 0);

			record.layers.push(layer);
			return layer;
		},
	};

	const renderer = new CanvasRenderer(new Surface(record, 1920, 1080));

	renderer.begin(scale, 0);
	return { renderer, ...record };
}

/** 64px 四方のガラス10個を描き、拡大率、読み取る画素数と結果の位置を確認する。 */
test("2倍表示の背景ぼかしは通常の効果と同じ48pxで、色変換は128画素四方だけ", (t) => {
	const { renderer, layers, reads, writes, draws, filters } = screen(t, 2);

	for (let i = 0; i < 10; i++) {
		renderer.pushClip(rect(i * 64, 0, 64, 64));
		renderer.backdrop(Float32Array.of(0, 24, ...SWAP));
		renderer.pop();
	}

	assert.equal(layers.length, 10);
	assert.equal(layers.reduce((sum, layer) => sum + layer.width * layer.height, 0), 1_088_000);
	assert.equal(reads.length, 10);
	assert.ok(reads.every(([, , w, h]) => w === 128 && h === 128));
	assert.deepEqual(reads[2], [144, 0, 128, 128]);
	assert.deepEqual(writes[2], [144, 0, 56, 34, 12, 255]);
	assert.deepEqual(draws[4], [112, 0, 416, 272, 0, 0, 416, 272]);
	assert.deepEqual(draws[5], [112, 0]);

	renderer.pushFilter(Float32Array.of(0, 24));
	renderer.popFilter();
	assert.deepEqual(filters, Array(11).fill("blur(48px)"));
});

/** 90度の回転と2倍の拡大を掛ける前後の、切り抜き同士の交差を調べる。 */
test("変形とパスの内側で影をずらし、閉じたら外側の切り抜きを復元する", (t) => {
	const { renderer, reads, draws, filters } = screen(t);

	renderer.pushClip(rect(100, 60, 40, 50));
	renderer.pushTransform(Float32Array.of(0, 2, -2, 0, 150, 50));
	renderer.pushClip(rect(2, 3, 20, 12));
	renderer.pushClipPath(Float32Array.of(0, 2, 3, 1, 22, 3, 1, 22, 15, 4));
	renderer.backdrop(Float32Array.of(1, 3, 5, 2, 10, 20, 30, 255, ...SWAP));
	renderer.pop();
	renderer.pop();
	renderer.pop();

	assert.deepEqual(filters, ["drop-shadow(-10px 6px 4px rgba(10, 20, 30, 1))"]);
	assert.deepEqual(draws[0], [98, 38, 64, 78, 0, 0, 64, 78]);
	assert.deepEqual(reads[0], [22, 22, 20, 34]);

	renderer.backdrop(Float32Array.of(...SWAP));
	renderer.pop();
	assert.deepEqual(reads[1], [0, 0, 40, 50]);
	assert.deepEqual(draws.at(-1), [100, 60]);
});

/** 先に色変換するときは、後のぼかしが参照する余白にも同じ色変換が必要。 */
test("ぼかしより前の色変換は余白を含め、最後の色変換は余白を除く", (t) => {
	const { renderer, reads, filters } = screen(t);

	renderer.pushClip(rect(30.25, 20.5, 10, 4));
	renderer.backdrop(Float32Array.of(...SWAP, 0, 2, ...SWAP));
	renderer.pop();
	assert.deepEqual(reads, [[0, 0, 23, 17], [6, 6, 11, 5]]);
	assert.deepEqual(filters, ["blur(2px)"]);
});

/** 横だけ2倍にした面は、ぼかしをかける間だけ縦も2倍にして戻す。 */
test("縦横で倍率が違うときは切り出した部分だけを伸ばす。色の変換だけなら伸ばさない", (t) => {
	const { renderer, reads, draws, layers, filters } = screen(t);
	const previous = globalThis.DOMMatrix;

	t.after(() => {
		if (previous === undefined) {
			delete globalThis.DOMMatrix;
		} else {
			globalThis.DOMMatrix = previous;
		}
	});

	globalThis.DOMMatrix = class {
		/** この試験で使う拡大と平行移動だけを受け取る。 */
		constructor([a, b, c, d, e, f]) {
			assert.equal(b, 0);
			assert.equal(c, 0);
			Object.assign(this, { a, b, c, d, e, f });
		}

		/** 拡大と平行移動を逆にたどる。 */
		inverse() {
			const { a, d, e, f } = this;

			return new DOMMatrix([1 / a, 0, 0, 1 / d, -e / a, -f / d]);
		}

		/** 拡大の前に平行移動を挟む。 */
		translate(x, y) {
			const { a, d, e, f } = this;

			return new DOMMatrix([a, 0, 0, d, e + a * x, f + d * y]);
		}
	};

	renderer.pushTransform(Float32Array.of(2, 0, 0, 1, 0, 0));
	renderer.pushClip(rect(30, 40, 10, 12));
	renderer.backdrop(Float32Array.of(0, 2));
	assert.deepEqual(filters, ["blur(4px)"]);
	assert.deepEqual(draws[0], [48, 28, 44, 36, 0, 0, 44, 36]);
	assert.deepEqual(draws.at(-1), [48, 28]);
	assert.deepEqual(layers.map(({ width, height }) => [width, height]), [[44, 36], [44, 72], [44, 72]]);

	renderer.backdrop(Float32Array.of(...SWAP));
	renderer.pop();
	renderer.pop();
	assert.equal(layers.length, 4);
	assert.deepEqual(reads, [[0, 0, 20, 12]]);
	assert.deepEqual(draws.at(-1), [60, 40]);
});

/** 別の面の描画には外側の切り抜きが及ばない。 */
test("半透明の面と射影の面では、それぞれの座標を使う", (t) => {
	const { renderer, reads } = screen(t);
	const matrix = Float32Array.of(...SWAP);

	renderer.pushClip(rect(0, 0, 20, 20));
	renderer.pushOpacity(0.5);
	renderer.pushClip(rect(90, 50, 12, 14));
	renderer.backdrop(matrix);
	renderer.pop();
	renderer.popOpacity();

	renderer.projector = { draw: () => null };
	renderer.pushProjection(
		Float32Array.of(1, 0, 0, 0, 1, 0, 0, 0, 1),
		Float32Array.of(1, 0, 0, 1, 30, 10),
		40,
		30,
	);
	renderer.pushClip(rect(0, 0, 16, 14));
	renderer.backdrop(matrix);
	renderer.pop();
	renderer.popProjection();

	renderer.backdrop(matrix);
	renderer.pop();
	assert.deepEqual(reads, [[0, 0, 12, 14], [0, 0, 10, 14], [0, 0, 20, 20]]);
});

/** 描画の途中からやり直しても、古い切り抜きは次の画面に残さない。 */
test("空の効果と画面外は省き、大きなぼかしの余白を各辺512画素に抑える", (t) => {
	const { renderer, layers, draws } = screen(t);

	renderer.backdrop(new Float32Array());
	renderer.pushClip(rect(2.1, 5.3, 1.2, 4));
	renderer.pushClip(rect(3.4, 5.3, 1.2, 4));
	renderer.backdrop(Float32Array.of(0, 24));
	renderer.pop();
	renderer.pop();
	renderer.pushClip(rect(2.1, 5.3, 0, 4));
	renderer.backdrop(Float32Array.of(0, 24));
	renderer.pop();
	renderer.pushClip(rect(-20, -20, 3, 3));
	renderer.backdrop(Float32Array.of(0, 24));
	assert.equal(layers.length, 0);

	renderer.begin(1, 0);
	renderer.pushClip(rect(950, 530, 20, 20));
	renderer.backdrop(Float32Array.of(0, 1000));
	renderer.pop();
	assert.deepEqual(draws[0], [438, 18, 1044, 1044, 0, 0, 1044, 1044]);
});

/** スクロール面の上で、各中間面の余白は合成時に一度だけ差し引く。 */
test("スクロール中の半透明とマスクを 3 段重ね、異なる倍率で座標が戻ることを確かめる", (t) => {
	const { renderer, draws } = screen(t);

	for (const scale of [1, 1.25, 1.5, 2, 2.5, 2.625, 3]) {
		renderer.resize(128 * scale, 160 * scale);
		renderer.begin(scale, 0);

		for (const top of [0, 2.5, 2304, 2.5, 0]) {
			renderer.pushTransform(Float32Array.of(1, 0, 0, 1, 11.25, 40 - top));
			const outer = renderer.context.getTransform();

			renderer.pushOpacity(0.75, 5);
			renderer.pushOpacity(0.25, 8);
			renderer.beginMask();

			const inner = renderer.context.getTransform();

			renderer.popOpacity();
			renderer.popOpacity(8);
			renderer.popOpacity(5);
			assert.deepEqual(renderer.context.getTransform(), outer);
			renderer.pop();
			assert.equal(draws.length, 3);

			const point = [inner.e, inner.f];

			for (const [x, y] of draws.splice(0)) {
				point[0] += x;
				point[1] += y;
			}

			assert.deepEqual(point, [11.25 * scale, (40 - top) * scale]);
		}
	}
});
