// `--submit` の指定の誤りと、足りない値をビルドの前に知らせることを確かめる。
// 本物のアカウントは使わず、何も送らない。使い方: node --experimental-strip-types scripts/verify-store-submit.ts <ruvo の CLI>
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/ruvo");
const work = mkdtempSync(join(tmpdir(), "ruvo-submit-"));
const app = join(work, "app");
const env = { ...process.env, RUVO_HOME: join(work, "home"), RUVO_PLAY_SERVICE_ACCOUNT: "" };

/** 端末ではないので、CLI は何も尋ねない。 */
function run(...args: string[]): { status: number | null; output: string } {
	const result = spawnSync(cli, args, { encoding: "utf8", env });

	return { status: result.status, output: result.stdout + result.stderr };
}

try {
	assert.equal(run("init", app).status, 0);

	// 送るのは配布版だけ。
	const debug = run("build", "android", "--submit", "--root", app);

	assert.notEqual(debug.status, 0);
	assert.match(debug.output, /--release/);

	// 鍵の指定がなくても作り、サービスアカウントがないことを知らせる。keytool が要る。
	const submit = run("build", "android", "--release", "--submit", "--root", app);

	assert.notEqual(submit.status, 0);
	assert.match(submit.output, /serviceAccount/);

	if (process.platform === "darwin") {
		writeFileSync(join(app, "icon.png"), "");
		writeFileSync(
			join(app, "ruvo.config.ts"),
			'export default { appId: "com.example.app", icon: "icon.png", signing: { ios: { apiKeyId: "A" } } };\n',
		);
		const partial = run("build", "ios", "--release", "--root", app);

		assert.notEqual(partial.status, 0);
		assert.match(partial.output, /apiIssuerId/);
	}

	console.log("ストアへ送る指定の確認に成功しました");
} finally {
	rmSync(work, { recursive: true, force: true });
}
