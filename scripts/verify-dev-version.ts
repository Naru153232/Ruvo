/**
 * クローンから入れた本体の `ruvo version` に、開発版の番号が付くことを調べる。
 *
 * `node --experimental-strip-types scripts/verify-dev-version.ts <ruvo の本体>`。
 * 先に `node scripts/install.ts` などで入れた本体を渡す。
 */
import { spawnSync } from "node:child_process";
import { resolve } from "node:path";

const ruvo = resolve(process.argv[2] ?? "ruvo");

for (const argument of ["version", "--version"]) {
	const result = spawnSync(ruvo, [argument], { encoding: "utf8", env: { ...process.env, RUVO_NO_UPDATE: "1" } });

	if (result.status !== 0 || !/^ruvo \d+\.\d+\.\d+ \(dev\.\d+( [0-9a-f]+)?\)$/.test(result.stdout.trim())) {
		throw new Error(`${argument} の表示が違います: ${result.stdout}${result.stderr}`);
	}
}

console.log("ok");
