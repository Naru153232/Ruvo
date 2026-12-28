/**
 * PATH に複数ある `ruvo` が、後に入れたもの1つにまとまることを確かめる。
 * 偽の npm、cargo、ruvo を一時フォルダーに作るので、実際に入れたものは変わらない。Unix 専用。
 */
import { execFileSync } from "node:child_process";
import { chmodSync, copyFileSync, existsSync, mkdirSync, lutimesSync, mkdtempSync, rmSync, symlinkSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/ruvo");
const work = mkdtempSync(join(tmpdir(), "ruvo-consolidate-"));

/** 実行できるシェルスクリプトを作る。 */
function script(path: string, body: string): void {
	mkdirSync(join(path, ".."), { recursive: true });
	writeFileSync(path, `#!/bin/sh\n${body}\n`);
	chmodSync(path, 0o755);
}

try {
	const prefix = join(work, "npm");
	const cargo = join(work, "cargo");
	const tools = join(work, "tools");
	const old = join(prefix, "lib/node_modules/@ruvodev/cli/bin/ruvo.mjs");
	const npmEntry = join(prefix, "bin/ruvo");

	script(old, 'echo "ruvo 999.0.0"');
	mkdirSync(join(prefix, "bin"), { recursive: true });
	symlinkSync(old, npmEntry);

	// 版が新しくても、先に入れたものは削除されることを確かめる。
	const before = new Date("2000-01-01T00:00:00Z");

	utimesSync(old, before, before);
	lutimesSync(npmEntry, before, before);

	// cargo で入れた場所には、確かめる本体そのものを置く。
	mkdirSync(join(cargo, "bin"), { recursive: true });
	copyFileSync(cli, join(cargo, "bin/ruvo"));

	const now = new Date();

	utimesSync(join(cargo, "bin/ruvo"), now, now);

	script(join(tools, "npm"), `/bin/rm -f "${npmEntry}"`);

	const output = execFileSync(join(cargo, "bin/ruvo"), ["consolidate"], {
		encoding: "utf8",
		stdio: ["ignore", "pipe", "pipe"],
		env: { HOME: work, CARGO_HOME: cargo, RUVO_HOME: join(work, "home"), RUVO_LANG: "en", PATH: [join(prefix, "bin"), join(cargo, "bin"), tools].join(":") },
	});

	if (existsSync(npmEntry) || !existsSync(join(cargo, "bin/ruvo"))) {
		throw new Error(`古い ruvo が削除されていません: ${output}`);
	}

	console.log("ruvo をまとめる検証が通りました");
} finally {
	rmSync(work, { recursive: true, force: true });
}
