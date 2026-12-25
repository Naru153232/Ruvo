/**
 * ビルドのキャッシュ (型検査の記録と、ネイティブコードの再利用) を検証する。
 * 同じ入力では再利用し、変えたファイルは作り直すことを確かめる。
 * 実行例: node --experimental-strip-types scripts/verify-build-cache.ts
 */
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const source = resolve(import.meta.dirname, "..");

execFileSync("cargo", ["test", "--package", "velix-cli", "--bin", "velix", "reuse"], {
	cwd: source,
	stdio: "inherit",
});

const work = mkdtempSync(join(tmpdir(), "velix-cache-"));
const app = join(work, "app");

/** このリポジトリの CLI で型検査し、終了コードを返す。 */
function check(): number | null {
	const args = ["run", "--quiet", "--package", "velix-cli", "--", "--source", source];

	return spawnSync("cargo", [...args, "check", "--root", app], { cwd: source, stdio: "inherit" }).status;
}

try {
	execFileSync("cargo", ["run", "--quiet", "--package", "velix-cli", "--", "create", app], {
		cwd: source,
		stdio: "inherit",
	});
	assert.equal(check(), 0);
	assert.ok(existsSync(join(app, ".velix/cache/typecheck.tsbuildinfo")));

	// 記録があっても、書き換えた内容の型エラーは見逃さない。
	writeFileSync(join(app, "src/bad.ts"), 'export const n: number = "x";\n');
	assert.notEqual(check(), 0);
	assert.notEqual(check(), 0);
	writeFileSync(join(app, "src/bad.ts"), "export const n: number = 1;\n");
	assert.equal(check(), 0);
} finally {
	rmSync(work, { recursive: true, force: true });
}

console.log("ビルドのキャッシュを検証しました");
