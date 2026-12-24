// `build --release` が、指定の不足を時間のかかる処理の前に知らせ、合言葉を出さないことを確かめる。
// 本物の鍵と証明書は使わない。使い方: node --experimental-strip-types scripts/verify-release.ts <velix の CLI>
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/velix");
const work = mkdtempSync(join(tmpdir(), "velix-release-"));
const app = join(work, "app");
const secret = "dummy-password-for-check";

/** 署名の環境変数を引き継がずに CLI を実行し、失敗の出力を返す。 */
function failure(config: string, ...args: string[]): string {
	const env = Object.fromEntries(
		Object.entries(process.env).filter(([name]) => !/^VELIX_(ANDROID|IOS)_/.test(name)),
	);

	writeFileSync(join(app, "velix.config.ts"), `export default { ${config} };\n`);
	const result = spawnSync(cli, ["build", ...args, "--root", app], {
		encoding: "utf8", timeout: 600000, env: { ...env, VELIX_ANDROID_KEYSTORE_PASSWORD: secret },
	});
	const output = result.stdout + result.stderr;

	assert.notEqual(result.status, 0, output);
	assert.ok(!output.includes(secret), "合言葉が出力されました");
	return output;
}

try {
	assert.equal(spawnSync(cli, ["create", app], { encoding: "utf8" }).status, 0);
	const id = 'appId: "dev.velix.verify.release"';

	assert.match(failure("", "android", "--release"), /appId/);
	assert.match(failure(id, "android", "--release"), /VELIX_ANDROID_KEYSTORE/);
	assert.match(failure(id, "android", "--release", "--format", "apk"), /aab/);
	assert.match(failure(id, "ios", "--release"), /VELIX_IOS_IDENTITY/);
	assert.match(failure(id, "web", "--release"), /--release/);
	assert.match(failure(`${id}, buildNumber: 0`, "android", "--release"), /buildNumber/);
	console.log("提出用ビルドの指定の確認に成功しました");
} finally {
	rmSync(work, { recursive: true, force: true });
}
