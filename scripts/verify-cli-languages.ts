/**
 * CLI の表示が言語の指定で切り替わることを確かめる。
 */
import { execFileSync } from "node:child_process";
import { resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/ruvo");

for (const [language, expected] of [
	["ja", "Hello Ruvo のプロジェクトを作成する"],
	["en_US.UTF-8", "Create a Hello Ruvo project"],
	["fr_FR.UTF-8", "Create a Hello Ruvo project"],
] as const) {
	const help = execFileSync(cli, ["--help"], {
		encoding: "utf8",
		env: { ...process.env, RUVO_LANG: language },
	});

	if (!help.includes(expected)) {
		throw new Error(`${language} の表示が違います: ${help}`);
	}
}

console.log("CLI の言語の検証が通りました");
