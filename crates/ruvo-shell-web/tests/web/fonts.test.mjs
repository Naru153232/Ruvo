/** 素材の削除と、後から届く Web フォントの読み込み完了を確かめる。 */

import assert from "node:assert/strict";
import { test } from "node:test";
import { Fonts } from "../../web/fonts.js";

test("同名の書体でも、素材を単位に解放し、古い通知は無視する", async (t) => {
	const active = new Set();
	const pending = [];
	let changes = 0;

	/** テストの最後にグローバルの値を戻す。 */
	function replace(name, value) {
		const original = Object.getOwnPropertyDescriptor(globalThis, name);

		t.after(() => {
			if (original) {
				Object.defineProperty(globalThis, name, original);
			} else {
				delete globalThis[name];
			}
		});
		Object.defineProperty(globalThis, name, { configurable: true, value });
	}

	/** 準備が終わる時刻をテストで選べる書体。 */
	class Face {
		status = "loading";

		/** 読めない名前は書体の作成時に断る。 */
		constructor(family) {
			if (!family) {
				throw new Error("名前がありません");
			}
		}

		/** 準備の完了を待つ。 */
		load() {
			return new Promise((resolve) => pending.push(resolve));
		}
	}

	replace("FontFace", Face);
	replace("document", {
		fonts: active,
		createElement: () => ({ getContext: () => ({}) }),
	});
	const fonts = new Fonts(() => changes++);
	const bytes = new Uint8Array();

	fonts.add("Demo", "400", false, bytes, 1);
	fonts.add("Demo", "700", false, bytes, 1);
	fonts.add("Demo", "400", false, bytes, 2);
	fonts.add("Other", "400", false, bytes);
	assert.equal(fonts.add("", "400", false, bytes, 3), false);
	assert.equal(active.size, 4);
	fonts.release(1);
	fonts.release(1);
	assert.equal(active.size, 2);

	for (const resolve of pending) {
		resolve();
	}

	await Promise.resolve();
	assert.equal(changes, 2);
	fonts.release(2);
	assert.equal(active.size, 1);
});
