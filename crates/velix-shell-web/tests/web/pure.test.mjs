/**
 * ブラウザに依存しない計算を確かめる。
 *
 * 実行: node --test crates/velix-shell-web/tests/web/
 */

import assert from "node:assert/strict";
import { test } from "node:test";
import { splitId } from "../../web/accessibility.js";
import { Images, imageType } from "../../web/images.js";
import { findLocation } from "../../web/script-host.js";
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

test("失敗の理由にプレビューの URL を含めず、解放済みの画像を保持しない", async (t) => {
	const failed = [];
	/** 画像を読み込めないブラウザを用意する。 */
	class BrokenImage {
		/** 正常な画素を受け取れなかったことを通知する。 */
		async decode() { throw new Error("decode"); }
	}
	const original = Object.getOwnPropertyDescriptor(globalThis, "Image");
	t.after(() => {
		if (original) Object.defineProperty(globalThis, "Image", original);
		else delete globalThis.Image;
	});
	globalThis.Image = BrokenImage;
	const images = new Images((id, width, height, error) => failed.push([id, error]));
	await images.load(1, "blob:https://example.test/preview");
	const job = images.load(2, "blob:https://example.test/previous");
	images.release(2);
	await job;
	assert.deepEqual(failed, [[1, "一時画像を読み込めません"]]);
	assert.equal(images.get(1), undefined);
	assert.equal(images.get(2), undefined);
});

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
