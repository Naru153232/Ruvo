/**
 * ブラウザに依存しない計算を確かめる。
 *
 * 実行: node --test crates/ruvo-shell-web/tests/web/
 */

import assert from "node:assert/strict";
import { test } from "node:test";
import { splitId } from "../../web/accessibility.js";
import { LineMap } from "../../web/evaluate.js";
import { Images, imageType } from "../../web/images.js";
import { encodeError, findLocation } from "../../web/script-host.js";
import { flattened, projected } from "../../web/projector.js";
import { parseSettings } from "../../web/settings.js";
import { compositionRange } from "../../web/text-input.js";
import { keyboardOverlap } from "../../web/viewport.js";

test("設定は CLI が開いたローカルの WebSocket だけを受け付ける", () => {
	const token = "a".repeat(64);
	const url = "ws://127.0.0.1:41234";

	assert.deepEqual(parseSettings({ url, token }), { url, token });
	const storageScope = "c4".repeat(32);

	assert.deepEqual(parseSettings({ url, token, storageScope }), { url, token, storageScope });

	for (const invalid of ["", "x".repeat(64), "relative/path", null]) {
		assert.equal(parseSettings({ url, token, storageScope: invalid }), null);
	}

	for (const value of [
		"ws://127.0.0.1", "ws://127.0.0.1.example.com:4000", "ws://name@127.0.0.1:4000",
		"ws://192.168.0.5:4000", "http://127.0.0.1:4000", url + "?data", "壊れた値",
	]) {
		assert.equal(parseSettings({ url: value, token }), null);
	}
});

test("接続設定の欠落と形式不正を拒否する", () => {
	const url = "ws://127.0.0.1:41234";

	for (const value of [null, {}, { url }, { url, token: 1 }, { url, token: "abc" }]) {
		assert.equal(parseSettings(value), null);
	}
});

test("ブラウザごとのスタックから、アプリの最初の位置を探す", () => {
	const chrome = [
		"TypeError: x (y:1:2) is not a function",
		"    at App (src/App.tsx:3:5)",
		"    at eval (http://127.0.0.1:1/script-host.js:1:1)",
	].join("\n");
	const safari = [
		"eval code@",
		"evaluate@http://127.0.0.1:1/script-host.js:80:12",
		"App@src/App.tsx:3:5",
	].join("\n");
	const firefox = "App@src/App.tsx:3:5\n@http://127.0.0.1:1/main.js:1:1";
	const expected = { module: "src/App.tsx", line: "3", column: "5" };

	assert.deepEqual(findLocation(safari), expected);
	assert.deepEqual(findLocation(firefox), expected);
	assert.deepEqual(findLocation(chrome.split("\n").slice(1).join("\n")), expected);
	assert.equal(findLocation("Error\n    at http://127.0.0.1:1/main.js:1:1"), null);
	assert.equal(findLocation("    at wasm://wasm/0a1b:wasm-function[3]:0x12"), null);
});

for (const [language, message] of [
	["ja-JP", "一時画像を読み込めません"],
	["en-US", "Cannot load the temporary image"],
]) {
	test(`失敗の理由にプレビューの URL を含めず、解放済みの画像を保持しない (${language})`, async (t) => {
		await checkBrokenImages(t, language, message);
	});
}

/**
 * 読み込めない画像の通知と解放を、指定した言語のブラウザで確かめる。
 *
 * @param {import("node:test").TestContext} t 後始末を登録するテスト
 * @param {string} language ブラウザの言語
 * @param {string} message 一時画像の失敗の文
 */
async function checkBrokenImages(t, language, message) {
	/** @type {[number, string][]} */
	const failed = [];

	t.mock.getter(navigator, "language", () => language);

	/** 画像を読み込めないブラウザを用意する。 */
	class BrokenImage {
		/** 正常な画素を受け取れなかったことを通知する。 */
		async decode() { throw new Error("decode"); }
	}
	const original = Object.getOwnPropertyDescriptor(globalThis, "Image");

	t.after(() => {
		if (original) {
			Object.defineProperty(globalThis, "Image", original);
		} else {
			delete globalThis.Image;
		}
	});
	globalThis.Image = BrokenImage;
	const images = new Images((id, width, height, error) => failed.push([id, error]));

	await images.load(1, "blob:https://example.test/preview");
	const job = images.load(2, "blob:https://example.test/previous");

	images.release(2);
	await job;
	assert.deepEqual(failed, [[1, message]]);
	assert.doesNotMatch(failed[0][1], /blob:|example\.test/);
	assert.equal(images.get(1), undefined);
	assert.equal(images.get(2), undefined);
}

test("SVG だけ種類を伝える", () => {
	const type = (/** @type {string} */ text) => imageType(new TextEncoder().encode(text));

	assert.equal(type('<svg xmlns="http://www.w3.org/2000/svg"/>'), "image/svg+xml");
	assert.equal(type('\ufeff<?xml version="1.0"?>\n<svg/>'), "image/svg+xml");
	assert.equal(type("<html></html>"), "");
	assert.equal(imageType(new Uint8Array([0x89, 0x50, 0x4e, 0x47])), "");
});

test("変換中の範囲を求める", () => {
	assert.deepEqual(compositionRange(1, "にほ", "前にほ後", 3), [1, 3]);
	// Android は、開始位置より前にある単語を変換中に戻す。
	assert.deepEqual(compositionRange(9, "hellos", "say hellos", 10), [4, 10]);
	assert.deepEqual(compositionRange(0, "無", "ある", 2), [-1, -1]);
	assert.deepEqual(compositionRange(2, "", "ab", 2), [2, 2]);
});

test("キーボードが覆う高さを求める", () => {
	assert.equal(keyboardOverlap(800, null), 0);
	assert.equal(keyboardOverlap(800, { height: 500, offsetTop: 0, scale: 1 }), 300);
	assert.equal(keyboardOverlap(800, { height: 500, offsetTop: 100, scale: 1 }), 200);
	assert.equal(keyboardOverlap(800, { height: 400, offsetTop: 0, scale: 2 }), 0);
});

test("読み上げ操作は 64 ビットの要素番号を丸めない", () => {
	assert.deepEqual(splitId("0"), [0, 0]);
	assert.deepEqual(splitId("9007199254740993"), [1, 2097152]);
	assert.deepEqual(splitId("18446744073709551615"), [4294967295, 4294967295]);
});

test("行番号から、評価したモジュールと位置を割り出す", () => {
	const lines = new LineMap();
	const start = lines.reserve("src/a.ts", "1");

	assert.equal(start, 0);
	assert.equal(lines.reserve("src/App.tsx", "1\n2"), 1024);
	assert.equal(lines.reserve("src/App.tsx", "1\n2\n3"), 1024, "行が増えても同じ範囲を使う");
	assert.deepEqual(lines.find(1), { name: "src/a.ts", line: 1 });
	assert.deepEqual(lines.find(1024), { name: "src/a.ts", line: 1024 });
	assert.deepEqual(lines.find(1026), { name: "src/App.tsx", line: 2 });
	assert.equal(lines.find(5000), null);
	assert.equal(lines.find(/** @type {any} */ (undefined)), null);

	const moved = lines.reserve("src/a.ts", "\n".repeat(1500));

	assert.equal(moved, 2048);
	assert.deepEqual(lines.find(3), { name: "src/a.ts", line: 3 }, "更新前の関数の位置も分かる");
	assert.deepEqual(lines.find(moved + 1500), { name: "src/a.ts", line: 1500 });
});

test("位置がスタックにない例外にだけ、割り出した位置を補う", (t) => {
	const lines = new LineMap();
	const error = Object.assign(new Error("失敗"), { stack: "press@\neval@[native code]", line: 3, column: 7 });

	lines.reserve("src/App.tsx", "1\n2\n3");
	Object.assign(globalThis, { __ruvoStack: (/** @type {unknown} */ value) => lines.describe(value) });
	t.after(() => Reflect.deleteProperty(globalThis, "__ruvoStack"));

	assert.equal(encodeError(error, ""), ["Error: 失敗", "src/App.tsx", "3", "7"].join("\u001f"));
	Object.assign(error, { sourceURL: "http://127.0.0.1:1/surface.js" });
	assert.equal(lines.describe(error), error.stack, "ホストのファイルの行番号は使わない");
});

test("長すぎるタイマーは、ブラウザが待てる上限で切る", async (context) => {
	// 読み込むだけで診断の表示欄を探すので、何もない文書を置く。
	Object.assign(globalThis, { document: { getElementById: () => null, querySelector: () => null } });
	context.after(() => Reflect.deleteProperty(globalThis, "document"));
	const { WasmHost } = await import("../../web/wasm-host.js");
	/** @type {number[]} */
	const delays = [];

	context.mock.method(globalThis, "setTimeout", (/** @type {() => void} */ _run, /** @type {number} */ delay) => {
		delays.push(delay);
		return 0;
	});

	for (const delay of [-1, 0, 100, 2 ** 31, 1e15]) {
		WasmHost.prototype.wakeAfter.call(/** @type {any} */ ({ wakeTimer: 0 }), delay);
	}

	assert.deepEqual(delays, [0, 100, 2 ** 31 - 1, 2 ** 31 - 1]);
});

test("射影変換に外側の変形を重ね、指定した点のまわりで平らにする", () => {
	const outer = { a: 2, b: 0, c: 0, d: 2, e: 10, f: 0 };
	const whole = projected(outer, [1, 0, 0, 0, 1, 0, 0.01, 0, 1]);

	assert.deepEqual(whole, [2.1, 0, 10, 0, 2, 0, 0.01, 0, 1]);

	// (100, 50) は、2で割った (50, 25) を2倍して右へ10ずらした位置に移る。
	const [a, b, c, d, e, f] = flattened(whole, 100, 50);

	assert.ok(Math.abs(a * 100 + c * 50 + e - 110) < 1e-9);
	assert.ok(Math.abs(b * 100 + d * 50 + f - 50) < 1e-9);
	assert.deepEqual([d, b], [1, -0.25]);
});
