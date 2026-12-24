/**
 * create-velix と `velix` の起動役を、CLI 本体の代役で調べる。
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

const sdk = JSON.parse(readFileSync(at("packages/velix/package.json"), "utf8"));
const creator = JSON.parse(readFileSync(at("packages/create-velix/package.json"), "utf8"));

check(creator.dependencies.velix === sdk.version, "create-velix と velix の版がそろっていません");
check(creator.version === sdk.version, "create-velix の版が違います");
check(sdk.exports["./bin/velix.mjs"] === sdk.bin.velix, "起動役が公開されていません");

// 代役の本体は shell script なので、Windows では起動の確認を省く。
if (process.platform !== "win32") {
	const work = mkdtempSync(join(tmpdir(), "velix-create-"));

	try {
		const fake = join(work, "fake-velix");

		writeFileSync(fake, '#!/bin/sh\necho "$@"\n');
		chmodSync(fake, 0o755);

		const result = spawnSync(process.execPath, [at("packages/create-velix/bin/create-velix.mjs"), "my-app"], {
			encoding: "utf8",
			env: { ...process.env, VELIX_BIN: fake },
		});

		check(result.status === 0, `create-velix が失敗しました: ${result.stderr}`);
		check(result.stdout.trim() === "create my-app", "velix create に名前が渡っていません");
	} finally {
		rmSync(work, { recursive: true, force: true });
	}
}

console.log("create-velix の構成を確認しました");
