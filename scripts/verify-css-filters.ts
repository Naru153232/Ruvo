/**
 * CPU 描画が filter（ぼかし、影、色の行列）と backdrop-filter を画素に反映することを確かめる。
 * 判定は crates/velix-render-cpu/examples/filters.rs が行い、このスクリプトは結果を返す。
 *
 * 実行: node --experimental-strip-types scripts/verify-css-filters.ts
 */
import { spawnSync } from "node:child_process";

const result = spawnSync("cargo", ["run", "--quiet", "-p", "velix-render-cpu", "--example", "filters"], {
	stdio: "inherit",
});

process.exit(result.status ?? 1);
