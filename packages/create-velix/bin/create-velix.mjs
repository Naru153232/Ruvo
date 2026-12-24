#!/usr/bin/env node
// `bun create velix` / `npm create velix` の入口。雛形は持たず、`velix create` をそのまま使う。

import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { createRequire } from "node:module";
import { createInterface } from "node:readline/promises";
import { fileURLToPath } from "node:url";

/** インストール済みの `velix`、なければ同じリポジトリ内の起動役を使う。 */
function launcher() {
	try {
		return createRequire(import.meta.url).resolve("velix/bin/velix.mjs");
	} catch {
		const local = fileURLToPath(new URL("../../velix/bin/velix.mjs", import.meta.url));

		return existsSync(local) ? local : undefined;
	}
}

/** 名前が引数になければ、端末の場合だけ尋ねる。 */
async function projectName() {
	const given = process.argv[2];

	if (given || !process.stdin.isTTY) {
		return given;
	}

	const prompt = createInterface({ input: process.stdin, output: process.stdout });

	try {
		return (await prompt.question("プロジェクト名 (my-app): ")).trim() || "my-app";
	} finally {
		prompt.close();
	}
}

const name = await projectName();
const velix = launcher();

if (!name || name.startsWith("-")) {
	console.error("使い方: bun create velix <プロジェクト名>");
	process.exit(1);
}

if (!velix) {
	console.error("`velix` パッケージが見つかりません。インストールし直してください。");
	process.exit(1);
}

const child = spawn(process.execPath, [velix, "create", name], { stdio: "inherit" });

child.on("error", (error) => {
	console.error(`velix を起動できません: ${error.message}`);
	process.exit(1);
});

child.on("exit", (code) => {
	process.exit(code ?? 1);
});
