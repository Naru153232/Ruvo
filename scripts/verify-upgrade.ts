/**
 * `ruvo upgrade` の表示と外部コマンドを確かめる。実際の Git はビルド元の ID を読むだけ。
 * CLI の PATH には代役だけを置き、利用者の Git や cargo、開発版の番号には触れない。
 *
 * 使い方: node --experimental-strip-types scripts/verify-upgrade.ts [ruvo の場所]
 */
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { chmodSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { recordBuild } from "./lib/dev-version.ts";

const cli = resolve(process.argv[2] ?? "target/release/ruvo");

// Windows は実行中の本体を置き換えられず、シェルの代役も使えない。
if (process.platform !== "win32") {
	const commit = execFileSync("git", ["rev-parse", "--verify", "HEAD"], { encoding: "utf8" }).trim();
	const scratch = mkdtempSync(join(tmpdir(), "ruvo-upgrade-"));
	const log = join(scratch, "calls.log");
	const home = join(scratch, "home");
	const env = { PATH: scratch, HOME: scratch, RUVO_HOME: home, CARGO_HOME: join(scratch, "cargo-home") };
	const pull = "git pull --ff-only --quiet";
	const identify = "git rev-parse --verify HEAD";
	const install = "cargo install --locked --path crates/ruvo-cli";
	const channel = readFileSync("rust-toolchain.toml", "utf8").match(/^\s*channel\s*=\s*"([^"]+)"/m)?.[1];
	assert.ok(channel);

	/** 更新を一回行い、その回だけの呼び出しを作業場所と共に確かめる。 */
	function upgrade(head: string, language = "ja", failure = "") {
		writeFileSync(log, "");
		const result = spawnSync(cli, ["upgrade"], {
			cwd: scratch,
			env: { ...env, RUVO_LANG: language, MOCK_HEAD: head, MOCK_FAILURE: failure },
			encoding: "utf8",
		});
		const calls = readFileSync(log, "utf8").trim().split("\n").map((line) => line.split("|"));

		for (const [folder] of calls) {
			assert.equal(folder, realpathSync("."));
		}

		return { ...result, calls: calls.map((call) => call[1]) };
	}

	try {
		for (const name of ["git", "cargo"]) {
			const stub = join(scratch, name);
			const reply = name === "git"
				? `case "$1 $2" in
  "pull --ff-only") if [ "$MOCK_FAILURE" = pull ]; then echo offline >&2; exit 1; fi ;;
  "rev-parse --verify") [ -n "$MOCK_HEAD" ] || exit 1; echo "$MOCK_HEAD" ;;
  "rev-parse --short") [ -n "$MOCK_HEAD" ] || exit 1; echo a1b2c3d ;;
  *) exit 2 ;;
esac`
				: `if [ "$2" = --version ]; then
  [ "$MOCK_FAILURE" != no-proxy ] || exit 1
  if [ "$MOCK_FAILURE" = selector ] && [ "$1" = +nightly-test ]; then exit 1; fi
  exit 0
fi
echo "$RUVO_DEV_VERSION" > "$HOME/version"`;

			writeFileSync(stub, `#!/bin/sh\necho "$(pwd -P)|${name} $*" >> "$HOME/calls.log"\n${reply}\n`);
			chmodSync(stub, 0o755);
		}

		// 同じコミットでは何度呼んでも 1 行だけ。初回の番号は TypeScript が保存する。
		assert.equal(recordBuild(home), 1);
		const version = execFileSync(cli, ["version"], { env, encoding: "utf8" }).trim();

		for (const [language, message] of [["ja", "は最新です"], ["en", "is up to date"]]) {
			const same = upgrade(commit, language);

			assert.equal(same.status, 0, same.stderr);
			assert.equal(same.stdout, `${version} ${message}\n`);
			assert.equal(same.stderr, "");
			assert.deepEqual(same.calls, [pull, identify]);
			assert.equal(readFileSync(join(home, "dev-build"), "utf8"), "1");
		}

		// pull が失敗した場合は「最新」と表示せず、再導入もしない。
		const failed = upgrade(commit, "en", "pull");

		assert.equal(failed.status, 1);
		assert.equal(failed.stdout, "");
		assert.match(failed.stderr, /offline/);
		assert.deepEqual(failed.calls, [pull]);

		// rustup 非対応の cargo は、選択子の対応を確認してから通常の引数で一度だけ導入する。
		const changed = upgrade("a1b2c3d".padEnd(commit.length, "0"), "ja", "no-proxy");

		assert.equal(changed.status, 0, changed.stderr);
		assert.deepEqual(changed.calls, [
			pull, identify, "git rev-parse --short HEAD", `cargo +${channel} --version`, install,
		]);
		assert.equal(readFileSync(join(scratch, "version"), "utf8").trim(), "dev.2 a1b2c3d");

		// rustup のコマンドが見つからなくても、プロキシが指定を受け付ければ固定版を明示する。
		const unknown = upgrade("");

		assert.equal(unknown.status, 0, unknown.stderr);
		assert.deepEqual(unknown.calls, [
			pull, identify, "git rev-parse --short HEAD", `cargo +${channel} --version`,
			`cargo +${channel} install --locked --path crates/ruvo-cli`,
		]);
		assert.equal(readFileSync(join(scratch, "version"), "utf8").trim(), "dev.3");
		assert.equal(recordBuild(home), 4);

		// rustup の選択を優先し、取得できないときだけ固定版へ戻す。
		const rustup = join(scratch, "rustup");
		writeFileSync(rustup, `#!/bin/sh
[ "$1 $2" = "show active-toolchain" ] || exit 1
[ "$MOCK_FAILURE" != rustup ] || exit 1
echo "nightly-test (overridden by rust-toolchain.toml)"
`);
		chmodSync(rustup, 0o755);
		const pinned = upgrade("b".repeat(commit.length));

		assert.equal(pinned.status, 0, pinned.stderr);
		assert.deepEqual(pinned.calls, [
			pull, identify, "git rev-parse --short HEAD",
			"cargo +nightly-test --version",
			"cargo +nightly-test install --locked --path crates/ruvo-cli",
		]);
		const fallback = upgrade("b".repeat(commit.length), "ja", "rustup");
		assert.equal(fallback.status, 0, fallback.stderr);
		assert.deepEqual(fallback.calls, unknown.calls);
		const rejected = upgrade("b".repeat(commit.length), "ja", "selector");
		assert.equal(rejected.status, 0, rejected.stderr);
		assert.deepEqual(rejected.calls, [
			pull, identify, "git rev-parse --short HEAD", "cargo +nightly-test --version",
			`cargo +${channel} --version`, `cargo +${channel} install --locked --path crates/ruvo-cli`,
		]);
	} finally {
		rmSync(scratch, { recursive: true, force: true });
	}
}

console.log("upgrade の最新版判定と更新手順を確認しました");
