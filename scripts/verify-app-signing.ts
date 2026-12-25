// `init` がアプリの ID を書いた設定を作り、署名の指定の誤りをビルドの前に知らせることを確かめる。
// 本物の証明書は使わない。使い方: node --experimental-strip-types scripts/verify-app-signing.ts <ruvo の CLI>
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/ruvo");
const work = mkdtempSync(join(tmpdir(), "ruvo-signing-"));
const app = join(work, "2my-app");
const config = join(app, "ruvo.config.ts");

try {
	assert.equal(spawnSync(cli, ["init", app], { encoding: "utf8" }).status, 0);
	assert.match(readFileSync(config, "utf8"), /appId: "com\.ruvo\.app2myapp"/);

	// 利用者が書いた設定は、もう一度作っても残す。
	const own = 'export default { signing: { windows: { thumbprint: "abc" } } };\n';

	writeFileSync(config, own);
	rmSync(join(app, "src"), { recursive: true });
	rmSync(join(app, "tsconfig.json"));
	rmSync(join(app, "package.json"));
	assert.equal(spawnSync(cli, ["init", app], { encoding: "utf8" }).status, 0);
	assert.equal(readFileSync(config, "utf8"), own);

	// 対象の欄の誤りは、その対象をビルドしなくても知らせる。
	writeFileSync(config, 'export default { ios: { lang: "en" } };\n');
	const wrong = spawnSync(cli, ["build", "web", "--root", app], { encoding: "utf8" });

	assert.notEqual(wrong.status, 0);
	assert.match(wrong.stdout + wrong.stderr, /ios\.lang/);
	writeFileSync(config, own);

	if (process.platform === "win32") {
		const result = spawnSync(cli, ["build", "windows", "--root", app], { encoding: "utf8" });

		assert.notEqual(result.status, 0);
		assert.match(result.stdout + result.stderr, /thumbprint/);
	}

	console.log("アプリの ID と署名の指定の確認に成功しました");
} finally {
	rmSync(work, { recursive: true, force: true });
}
