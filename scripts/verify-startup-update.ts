/**
 * クローン版の起動時更新。使い捨ての cargo/bin に本体を写し、Git と cargo は代役を使う。
 * 元の作業ツリー、新しい本体の引数と再起動回数、通信を行わない条件を確かめる。
 */
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import {
	chmodSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/ruvo");

if (process.platform !== "win32") {
	const root = mkdtempSync(join(tmpdir(), "ruvo-startup-"));
	const cargo = join(root, "cargo");
	const bin = join(cargo, "bin");
	const path = join(bin, "ruvo");
	const log = join(root, "log");
	const launched = join(root, "launched");
	const commit = execFileSync("git", ["rev-parse", "HEAD"], { encoding: "utf8" }).trim();
	const next = (commit.startsWith("b") ? "c" : "b").repeat(commit.length);
	const args = ["--package-manager", "npm", "dev", "ios", "android", "--root", "my app"];

	/** シェルの代役は PATH の外のコマンドを検索しない。 */
	function stub(name: string, command: string): void {
		const file = join(bin, name);

		writeFileSync(file, `#!/bin/sh\nset -eu\necho "${name} $*" >> "$HOME/log"\n${command}\n`);
		chmodSync(file, 0o755);
	}

	/** 引数に誤りがある場合や更新を省いた場合は、空のプロジェクトで通常の処理が止まる。 */
	function run(argv: string[], options: NodeJS.ProcessEnv = {}) {
		writeFileSync(log, "");
		rmSync(launched, { force: true });
		writeFileSync(join(root, "head"), options.LOCAL ?? commit);
		copyFileSync(cli, path);
		const result = spawnSync(path, argv, {
			cwd: root,
			env: {
				PATH: bin, CARGO_HOME: cargo, HOME: root, RUVO_LANG: "en", RUVO_NO_CONSOLIDATE: "1",
				REMOTE: next, ...options,
			},
			encoding: "utf8", timeout: 15_000,
		});

		assert.ifError(result.error);
		const calls = readFileSync(log, "utf8").trim().split("\n").filter(Boolean);
		const restart = existsSync(launched) ? readFileSync(launched, "utf8").trim().split("\n") : [];

		return { calls, restart, status: result.status, error: result.stderr };
	}

	try {
		mkdirSync(bin, { recursive: true });
		stub("git", `case "$1" in
  status)
    printf '# branch.oid '; /bin/cat "$HOME/head"
    printf '\\n# branch.head main\\n# branch.upstream origin/main\\n# branch.ab +0 -0\\n'
    if [ -n "\${DIRTY:-}" ]; then echo '? unfinished'; fi ;;
  ls-remote)
    if [ "$REMOTE" = offline ]; then exit 1; fi
    printf '%s\\trefs/heads/main\\n' "$REMOTE" ;;
  fetch) [ -z "\${FAIL_FETCH:-}" ] ;;
  merge-base) exit 0 ;;
  merge) printf '%s' "$REMOTE" > "$HOME/head" ;;
  rev-parse) echo bbbbbbbb ;;
  *) exit 1 ;;
esac`);
		stub("cargo", `[ "$1" = install ] || exit 1
[ -z "\${FAIL_INSTALL:-}" ] || exit 1
/bin/cat > "$HOME/new" <<'SCRIPT'
#!/bin/sh
[ "$RUVO_CLI_RESTARTED" = 1 ] || exit 12
[ -z "\${RUVO_NO_UPDATE:-}" ] || exit 13
printf '%s\\n' "$@" > "$HOME/launched"
exit 17
SCRIPT
/bin/chmod +x "$HOME/new"
/bin/mv "$HOME/new" "$CARGO_HOME/bin/ruvo"`);

		// 新しい本体で一度だけ起動し、空白を含むパスや複数の対象、終了コードも引き継ぐ。
		for (const local of [commit, next]) {
			const result = run(args, { LOCAL: local });

			assert.equal(result.status, 17, result.error);
			assert.deepEqual(result.restart, args);
			assert.equal(result.calls.filter((s) => s.startsWith("cargo install ")).length, 1);
			assert.equal(result.calls.some((s) => s.startsWith("git merge ")), local !== next);
		}

		const ordinary = ["check", "--root", "missing"];

		for (const options of [{ REMOTE: commit }, { REMOTE: "offline" }, { DIRTY: "1" }, { FAIL_FETCH: "1" }]) {
			const result = run(ordinary, options);

			assert.deepEqual(result.restart, []);
			assert(!result.calls.some((s) => s.startsWith("cargo install ")));
			assert.equal(result.calls.some((s) => s.startsWith("git ls-remote ")), !options.DIRTY);
		}

		const failed = run(ordinary, { FAIL_INSTALL: "1" });

		assert.match(failed.error, /cargo failed/);
		assert.deepEqual(failed.restart, []);

		for (const name of ["CI", "RUVO_NO_UPDATE", "RUVO_NO_INSTALL", "RUVO_BIN", "RUVO_CLI_RESTARTED"]) {
			assert.deepEqual(run(ordinary, { [name]: "1" }).calls, [], name);
		}

		for (const argv of [
			[...ordinary, "--json"], [...ordinary, "--source", root], [...args, "--frozen"],
			["dev", "--help"], ["version"],
		]) {
			assert.deepEqual(run(argv).calls, [], argv.join(" "));
		}
	} finally {
		rmSync(root, { recursive: true, force: true });
	}
}

console.log("起動時の CLI 更新と引数の引き継ぎを確認しました");
