// DOM の画像と Blob URL を代役にし、展開の共有と中止時の解放を調べる。

import assert from "node:assert/strict";
import { test } from "node:test";
import { Images } from "../../web/images.js";

/** 展開を任意の順で終えられるようにする。 */
function setup(t) {
	const urls = new Set();
	const calls = [];
	const pending = [];
	let count = 0;

	globalThis.Image = class {
		naturalWidth = 80;
		naturalHeight = 40;

		/** 完了・失敗は呼び出し側から決める。 */
		decode() {
			return new Promise((resolve, reject) => pending.push({ resolve, reject, image: this }));
		}

		/** 中断後にも古い結果を返せるよう、ここでは完了させない。 */
		removeAttribute(key) { delete this[key]; }
	};
	t.after(() => delete globalThis.Image);
	t.mock.method(URL, "createObjectURL", () => {
		const url = "blob:" + count++;

		urls.add(url);
		return url;
	});
	t.mock.method(URL, "revokeObjectURL", (url) => {
		assert.ok(urls.delete(url));
	});

	const images = new Images((...args) => calls.push(args));

	return { urls, calls, pending, images };
}

test("100件の中止で最後の利用者が離れた時点で URL を解放する", async (t) => {
	const { urls, calls, pending, images } = setup(t);
	const requests = Array.from({ length: 100 }, (_, id) => images.loadData(id, Uint8Array.of(1, 2)));

	assert.equal(pending.length, 1);

	for (let id = 1; id < 100; id++) {
		images.release(id);
	}

	assert.equal(urls.size, 1);
	images.release(0);
	assert.equal(urls.size, 0);
	assert.equal(pending[0].image.src, undefined);
	assert.equal(images.pending.size, 0);
	pending[0].resolve();
	await Promise.all(requests);
	assert.deepEqual(calls, []);
	assert.equal(images.loaded.size, 0);
	assert.equal(images.data.size, 0);
});

test("同梱素材は世代ごとに展開し、展開後も利用者の通知と解放を分ける", async (t) => {
	const { urls, calls, pending, images } = setup(t);
	const source = Uint8Array.of(1, 2);
	const requests = [
		images.loadData(1, source, 10),
		images.loadData(2, source, 10),
		images.loadData(3, source, 11),
	];

	assert.equal(pending.length, 2);
	pending[1].resolve();
	pending[0].resolve();
	await Promise.all(requests);
	assert.equal(urls.size, 0);
	assert.equal(images.get(1), images.get(2));
	assert.notEqual(images.get(2), images.get(3));
	images.release(1);
	assert.equal(images.get(2), pending[0].image);
	const next = images.loadData(4, source, 10);

	assert.equal(calls.length, 3);
	await next;
	assert.deepEqual(calls.at(-1), [4, 80, 40, ""]);
	assert.equal(images.get(4), images.get(2));
	assert.equal(pending.length, 2);
	images.dispose();
	assert.equal(images.assets.size, 0);
	assert.equal(images.loaded.size, 0);
});

test("番号の再利用で古い結果を渡さず、失敗した中身は再試行できる", async (t) => {
	const { urls, calls, pending, images } = setup(t);
	const source = Uint8Array.of(1, 2);
	const first = images.loadData(1, source);

	source[1] = 3;
	const second = images.loadData(2, source);
	const third = images.loadData(1, source);

	assert.equal(pending.length, 2);
	pending[0].resolve();
	pending[1].reject();
	await Promise.all([first, second, third]);
	assert.equal(calls.length, 2);
	assert.ok(calls.every((args) => args[3]));
	assert.equal(images.data.size, 0);
	assert.equal(urls.size, 0);
	const retry = images.loadData(1, source);

	pending[2].resolve();
	await retry;
	assert.equal(images.get(1), pending[2].image);
});

test("通知の例外とホスト停止でも、一時 URL だけを解放する", async (t) => {
	const { urls, pending, images } = setup(t);

	images.onLoad = () => { throw new Error("通知失敗"); };
	const first = images.loadData(1, Uint8Array.of(1));

	pending[0].resolve();
	await assert.rejects(first, /通知失敗/);
	assert.equal(urls.size, 0);
	const second = images.loadData(2, Uint8Array.of(2));
	const third = images.load(3, "blob:external");

	assert.equal(urls.size, 1);
	images.dispose();
	await Promise.all([second, third]);
	assert.equal(urls.size, 0);
	assert.equal(images.loaded.size, 0);
});
