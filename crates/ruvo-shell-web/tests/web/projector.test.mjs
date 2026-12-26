// WebGL の初期化に失敗しても途中の資源を解放し、平面での描画に戻せることを確かめる。
import assert from "node:assert/strict";
import { test } from "node:test";
import { Projector } from "../../web/projector.js";

/** 2 個目のシェーダーを確保できなかった場合の後始末を確認する。 */
test("WebGL の初期化に失敗したらシェーダーとプログラムを手放す", (t) => {
	const deleted = [];
	const gl = {
		VERTEX_SHADER: 1,
		FRAGMENT_SHADER: 2,
		createProgram: () => "program",
		createShader: (kind) => kind === 1 ? "vertex" : null,
		shaderSource() {},
		compileShader() {},
		attachShader() {},
		deleteShader: (shader) => deleted.push(shader),
		deleteProgram: (program) => deleted.push(program),
	};

	const previous = globalThis.document;

	t.after(() => {
		if (previous === undefined) {
			delete globalThis.document;
		} else {
			globalThis.document = previous;
		}
	});
	globalThis.document = { createElement: () => ({ getContext: () => gl }) };
	const projector = new Projector();

	assert.equal(projector.draw({}, [], 1, 1), null);
	assert.deepEqual(deleted, ["vertex", "program"]);
});
