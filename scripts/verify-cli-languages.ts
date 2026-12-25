/**
 * CLI の表示が言語の指定で切り替わることを確かめる。
 */
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/ruvo");

for (const [language, expected] of [
	["ja", "Hello Ruvo のプロジェクトを作成する"],
	["en_US.UTF-8", "Create a Hello Ruvo project"],
	["sv_SE.UTF-8", "Create a Hello Ruvo project"],
] as const) {
	const help = execFileSync(cli, ["--help"], {
		encoding: "utf8",
		env: { ...process.env, RUVO_LANG: language },
	});

	if (!help.includes(expected)) {
		throw new Error(`${language} の表示が違います: ${help}`);
	}
}

// 保存した選択は、端末の言語より優先する。
const home = mkdtempSync(join(tmpdir(), "ruvo-language-"));
const env = { ...process.env, RUVO_LANG: "", RUVO_HOME: home, LANG: "ja_JP.UTF-8", LC_ALL: "" };

execFileSync(cli, ["language", "en"], { env });

if (!execFileSync(cli, ["--help"], { encoding: "utf8", env }).includes("Create a Hello Ruvo project")) {
	throw new Error("保存した言語が使われていません");
}

rmSync(home, { recursive: true, force: true });
console.log("CLI の言語の検証が通りました");
