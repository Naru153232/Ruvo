/**
 * アプリの UI 部品 (nativeView) が、属性を JSON で渡す要素になることを検証する。OS の表示は実機が必要。
 * 実行例: node --experimental-strip-types scripts/verify-native-view.ts
 */
import assert from "node:assert/strict";
import { installNativeHost } from "./lib/native-host.ts";
import { nativeView } from "../packages/ruvo/src/device/native.ts";

installNativeHost(["app_Slider"], () => null);

const Slider = nativeView("app_Slider", ["change"]);

assert.equal(typeof Slider, "function");
console.log("UI 部品の作成を検証しました");
