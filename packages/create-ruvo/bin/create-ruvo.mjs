#!/usr/bin/env node
// `bun create ruvo` / `npm create ruvo` の入口。雛形は持たず、`ruvo init` をそのまま使う。

import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { createRequire } from "node:module";
import { createInterface } from "node:readline/promises";
import { fileURLToPath } from "node:url";

/** 端末の言語が日本語かを返す。 */
function japanese() {
	const locale = process.env.RUVO_LANG || process.env.LANG || Intl.DateTimeFormat().resolvedOptions().locale;

	return locale.startsWith("ja");
}

/** インストール済みの `ruvo`、なければ同じリポジトリ内の起動役を使う。 */
function launcher() {
	try {
		return createRequire(import.meta.url).resolve("ruvo/bin/ruvo.mjs");
	} catch {
		const local = fileURLToPath(new URL("../../ruvo/bin/ruvo.mjs", import.meta.url));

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
		return (await prompt.question(japanese() ? "プロジェクト名 (my-app): " : "Project name (my-app): ")).trim() || "my-app";
	} finally {
		prompt.close();
	}
}

const name = await projectName();
const ruvo = launcher();

if (!name || name.startsWith("-")) {
	console.error(japanese() ? "使い方: bun create ruvo <プロジェクト名>" : "Usage: bun create ruvo <project name>");
	process.exit(1);
}

if (!ruvo) {
	console.error(japanese() ? "`ruvo` パッケージが見つかりません。インストールし直してください。" : "The `ruvo` package was not found. Please reinstall.");
	process.exit(1);
}

const child = spawn(process.execPath, [ruvo, "init", name], { stdio: "inherit" });

child.on("error", (error) => {
	console.error(japanese() ? `ruvo を起動できません: ${error.message}` : `Cannot start ruvo: ${error.message}`);
	process.exit(1);
});

child.on("exit", (code) => {
	process.exit(code ?? 1);
});
