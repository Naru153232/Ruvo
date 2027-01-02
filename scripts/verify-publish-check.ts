/**
 * 公開前の検査だけを実行する。作ったばかりのアプリで `ruvo check` が通るかを調べる。
 */
import { fileURLToPath } from "node:url";
import { checkNewApp } from "./lib/app-check.ts";

checkNewApp(fileURLToPath(new URL("..", import.meta.url)).replace(/[\\/]$/, ""));
console.log("公開前の検査に成功しました");
