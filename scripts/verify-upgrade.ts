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
import { recordBuild } from "./lib/dev-version.ts";

const cli = resolve(process.argv[2] ?? "target/release/ruvo");

// Windows の upgrade は手順を表示するだけで、コマンドを呼ばない。
if (process.platform !== "win32") {
	const scratch = mkdtempSync(join(tmpdir(), "ruvo-upgrade-"));
	const log = join(scratch, "calls.log");
	const home = join(scratch, "home");

	try {
		for (const name of ["git", "cargo"]) {
			const stub = join(scratch, name);

			const reply = name === "git"
				? 'if [ "$1" = rev-parse ]; then echo a1b2c3d; fi'
				: 'echo "$RUVO_DEV_VERSION" > "$HOME/version"';

			writeFileSync(stub, `#!/bin/sh\necho "$(pwd -P)|${name} $*" >> "$HOME/calls.log"\n${reply}\n`);
			chmodSync(stub, 0o755);
		}

		// 初回導入は TypeScript、更新は Rust が同じ番号の続きから始める。
		assert.equal(recordBuild(home), 1);
		execFileSync(cli, ["upgrade"], {
			cwd: scratch,
			env: { PATH: scratch, HOME: scratch, RUVO_HOME: home, CARGO_HOME: join(scratch, "cargo-home") },
			stdio: ["ignore", "pipe", "inherit"],
		});

		const calls = readFileSync(log, "utf8").trim().split("\n").map((line) => line.split("|"));

		assert.deepEqual(calls.map((call) => call[1]), [
			"git pull --ff-only",
			"git rev-parse --short HEAD",
			"cargo install --locked --path crates/ruvo-cli",
		]);
		assert.equal(readFileSync(join(scratch, "version"), "utf8").trim(), "dev.2 a1b2c3d");
		assert.equal(recordBuild(home), 3);

		// すべての呼び出しを CLI を作ったクローンで行う。
		for (const [folder] of calls) {
			assert.equal(folder, realpathSync("."));
		}
	} finally {
		rmSync(scratch, { recursive: true, force: true });
	}
}

console.log("upgrade が呼ぶコマンドを確認しました");
