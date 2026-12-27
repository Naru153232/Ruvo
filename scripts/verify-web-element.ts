/**
 * Web のカスタム要素の部品 (webElement) が作れることを検証する。表示の確認はブラウザが必要。
 * 実行例: node --experimental-strip-types scripts/verify-web-element.ts
 */
import assert from "node:assert/strict";
import { webElement } from "../packages/ruvo/src/device/native.ts";

assert.equal(typeof webElement("my-rating", ["change"]), "function");
console.log("カスタム要素の部品の作成を検証しました");
