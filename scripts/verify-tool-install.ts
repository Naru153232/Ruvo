/**
 * 足りない道具の案内と、許可がなければ導入しないことを調べる。
 * PATH と HOME を空のフォルダーにして、道具がない状態を作る。何も導入しない。
 *
 * 使い方: node --experimental-strip-types scripts/verify-tool-install.ts [ruvo の実行ファイル]
 */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/debug/ruvo");
const empty = mkdtempSync(join(tmpdir(), "ruvo-tools-"));
const env = { PATH: empty, HOME: empty, USERPROFILE: empty, ProgramFiles: empty, RUVO_LANG: "ja" };

/** 道具がない環境で `ruvo` を実行する。 */
function ruvo(...args: string[]): { status: number | null; stdout: string } {
	return spawnSync(cli, args, { cwd: empty, env, encoding: "utf8" });
}

try {
	const json = ruvo("doctor", "web", "--json");
	const report = JSON.parse(json.stdout.split("\n")[0]);
	const rust = report.checks.find((check: { name: string }) => check.name === "Rust");

	assert.equal(rust.ok, false);
	assert.equal(rust.url, "https://rustup.rs");

	const text = ruvo("doctor", "web");

	assert.notEqual(text.status, 0);
	assert.match(text.stdout, /入手先: https:\/\/rustup\.rs/);
	// 対話できない端末では尋ねず、何も実行しない。
	assert.doesNotMatch(text.stdout, /実行しますか/);

	// 対話できない端末では、PATH の設定も書き換えない。
	mkdirSync(join(empty, ".cargo", "bin"), { recursive: true });
	assert.equal(ruvo("path").status, 0);
	assert.ok(!existsSync(join(empty, ".profile")));

	// `--yes` なら 1 回だけ追記し、2 回目は重ねて書かない。Windows はレジストリを書くので調べない。
	if (process.platform !== "win32") {
		assert.equal(ruvo("path", "--yes").status, 0);
		assert.equal(ruvo("path", "--yes").status, 0);
		assert.equal(readFileSync(join(empty, ".profile"), "utf8").match(/export PATH=/g)?.length, 1);
	}
} finally {
	rmSync(empty, { recursive: true, force: true });
}

console.log("道具の案内と、許可なしで導入しないことを確認しました");
