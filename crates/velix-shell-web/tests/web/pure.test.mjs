/**
 * ブラウザに依存しない計算を確かめる。
 *
 * 実行: node --test crates/velix-shell-web/tests/web/
 */

import assert from "node:assert/strict";
import { test } from "node:test";
import { imageType } from "../../web/images.js";
import { findLocation } from "../../web/script-host.js";
import { isAllowedUrl, parseFragment } from "../../web/settings.js";
import { compositionRange } from "../../web/text-input.js";
import { keyboardOverlap } from "../../web/viewport.js";

test("接続先は自分のマシンか、ページの配信元に限る", () => {
	assert.ok(isAllowedUrl("ws://127.0.0.1:4000", "127.0.0.1"));
	assert.ok(isAllowedUrl("ws://[::1]:4000", "127.0.0.1"));
	assert.ok(isAllowedUrl("ws://192.168.0.5:4000", "192.168.0.5"));
	assert.ok(!isAllowedUrl("ws://example.com", "127.0.0.1"));
	assert.ok(!isAllowedUrl("ws://127.0.0.1.example.com", "127.0.0.1"));
	assert.ok(!isAllowedUrl("ws://127.0.0.1@example.com", "127.0.0.1"));
	assert.ok(!isAllowedUrl("http://127.0.0.1", "127.0.0.1"));
	assert.ok(!isAllowedUrl("壊れた値", "127.0.0.1"));
});

test("フラグメントから接続先とトークンを読む", () => {
	const url = "ws://127.0.0.1:4000";
	const hash = `#url=${encodeURIComponent(url)}&token=abc`;
	assert.deepEqual(parseFragment(hash, "127.0.0.1"), { url, token: "abc" });
	assert.equal(parseFragment("#token=abc", "127.0.0.1"), null);
	assert.equal(parseFragment(`#url=${encodeURIComponent(url)}`, "127.0.0.1"), null);
	assert.equal(parseFragment("", "127.0.0.1"), null);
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
