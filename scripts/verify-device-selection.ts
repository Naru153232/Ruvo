/**
 * 端末の指定 (`--device` とその別名、一覧から選ぶ指定) を調べる。端末は起動しない。
 *
 * 使い方: node --experimental-strip-types scripts/verify-device-selection.ts [ruvo の実行ファイル]
 */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/debug/ruvo");

/** 対話できない端末として `ruvo` を実行する。 */
function ruvo(...args: string[]): { status: number | null; stdout: string; stderr: string } {
	return spawnSync(cli, args, { encoding: "utf8", env: { ...process.env, RUVO_LANG: "en" } });
}

const help = ruvo("dev", "--help");

assert.equal(help.status, 0);
assert.match(help.stdout, /-d, --device \[<DEVICE>\]/);
assert.match(help.stdout, /--simulator/);

// 起動先が iOS と Android でなければ、一覧は出せない。
const web = ruvo("dev", "web", "--device", "--root", "examples/counter");

assert.notEqual(web.status, 0);
assert.match(web.stderr, /To choose from a list/);

// 起動先の端末の名前を知らせる文は、どの言語の表にもある。
for (const file of readdirSync("crates/ruvo-cli/locales")) {
	const table = readFileSync(`crates/ruvo-cli/locales/${file}`, "utf8");

	assert.match(table, /^Launching on \{\}\t.*\{\}/m, file);
}
