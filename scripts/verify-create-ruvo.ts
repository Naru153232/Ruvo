/**
 * create-ruvo と `ruvo` の起動役を、CLI 本体の代役で調べる。
 */
import { spawnSync } from "node:child_process";
import { chmodSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

/** リポジトリ内のファイルの場所。 */
function at(path: string): string {
	return fileURLToPath(new URL(`../${path}`, import.meta.url));
}

/** 条件を満たさなければ失敗にする。 */
function check(condition: boolean, message: string): void {
	if (!condition) {
		throw new Error(message);
	}
}

const sdk = JSON.parse(readFileSync(at("packages/ruvo/package.json"), "utf8"));
const creator = JSON.parse(readFileSync(at("packages/create-ruvo/package.json"), "utf8"));

check(creator.dependencies.ruvo === sdk.version, "create-ruvo と ruvo の版がそろっていません");
check(creator.version === sdk.version, "create-ruvo の版が違います");
check(sdk.exports["./bin/ruvo.mjs"] === sdk.bin.ruvo, "起動役が公開されていません");

// 代役の本体は shell script なので、Windows では起動の確認を省く。
if (process.platform !== "win32") {
	const work = mkdtempSync(join(tmpdir(), "ruvo-create-"));

	try {
		const fake = join(work, "fake-ruvo");

		writeFileSync(fake, '#!/bin/sh\necho "$@"\n');
		chmodSync(fake, 0o755);

		const result = spawnSync(process.execPath, [at("packages/create-ruvo/bin/create-ruvo.mjs"), "my-app"], {
			encoding: "utf8",
			env: { ...process.env, RUVO_BIN: fake },
		});

		check(result.status === 0, `create-ruvo が失敗しました: ${result.stderr}`);
		check(result.stdout.trim() === "create my-app", "ruvo create に名前が渡っていません");
	} finally {
		rmSync(work, { recursive: true, force: true });
	}
}

console.log("create-ruvo の構成を確認しました");
