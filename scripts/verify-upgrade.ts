/**
 * `ruvo upgrade` が呼ぶコマンドを代役で調べる。git の更新も cargo の導入も実際には行わない。
 * PATH を代役だけのフォルダーにするため、本物の git と cargo は見つからない。
 *
 * 使い方: node --experimental-strip-types scripts/verify-upgrade.ts [ruvo の場所]
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { chmodSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/ruvo");

// Windows の upgrade は手順を表示するだけで、コマンドを呼ばない。
if (process.platform !== "win32") {
	const scratch = mkdtempSync(join(tmpdir(), "ruvo-upgrade-"));
	const log = join(scratch, "calls.log");

	try {
		for (const name of ["git", "cargo"]) {
			const stub = join(scratch, name);

			writeFileSync(stub, `#!/bin/sh\necho "$(pwd -P)|${name} $*" >>"${log}"\n`);
			chmodSync(stub, 0o755);
		}

		execFileSync(cli, ["upgrade"], {
			cwd: scratch,
			env: { PATH: scratch, HOME: scratch, CARGO_HOME: join(scratch, "cargo-home") },
			stdio: ["ignore", "pipe", "inherit"],
		});

		const calls = readFileSync(log, "utf8").trim().split("\n").map((line) => line.split("|"));

		assert.deepEqual(calls.map((call) => call[1]), [
			"git pull --ff-only",
			"cargo install --locked --path crates/ruvo-cli",
		]);

		// どちらも、CLI を作ったクローンで実行する。
		for (const [folder] of calls) {
			assert.equal(folder, realpathSync("."));
		}
	} finally {
		rmSync(scratch, { recursive: true, force: true });
	}
}

console.log("upgrade が呼ぶコマンドを確認しました");
