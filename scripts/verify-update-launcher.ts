/**
 * 起動役の引数判定を実行して確かめる。通信、導入、CLI の起動はすべて代役を使う。
 * node --experimental-strip-types scripts/verify-update-launcher.ts
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { posix } from "node:path";
import { fileURLToPath } from "node:url";

// Node.js 22 と 24 では、モジュールを隔離して実行する機能の有効化が必要。
if (!process.execArgv.includes("--experimental-vm-modules")) {
	execFileSync(process.execPath, [
		"--experimental-vm-modules", "--experimental-strip-types", fileURLToPath(import.meta.url),
	], { stdio: "inherit" });
	process.exit(0);
}

const { createContext, SourceTextModule, SyntheticModule } = await import("node:vm");
const launcher = readFileSync(new URL("../packages/ruvo/bin/ruvo.mjs", import.meta.url), "utf8");

/** 予想していないファイル操作やプロセスの終了があれば失敗させる。 */
function unexpected(): never {
	throw new Error("起動役が予期しない操作を要求しました");
}

/** npm でグローバルに導入され、新しい版が公開済みの環境を用意する。 */
async function invoke(args: string[], env: Record<string, string> = {}, development = false) {
	const root = "/example/lib/node_modules";
	const script = root + "/@ruvodev/cli/bin/ruvo.mjs";
	const devBinary = "/example/.cargo/bin/ruvo";
	const calls = { requests: 0, installs: 0, launches: 0, restarted: false };
	const require = Object.assign(() => ({ version: "1.0.0" }), {
		resolve: (name: string) => root + "/" + name,
	});
	const modules: Record<string, Record<string, unknown>> = {
		"node:child_process": {
			/** npm のグローバルディレクトリ照会と更新を記録する。 */
			spawnSync(program: string, argv: string[], opts: { env?: NodeJS.ProcessEnv }) {
				if (development && program === devBinary) {
					assert.deepEqual([...argv], ["version"]);
					assert.equal(opts.env?.RUVO_NO_UPDATE, "1");
					assert.equal(opts.env?.RUVO_NO_CONSOLIDATE, "1");
					return { status: 0, stdout: "ruvo 1.0.0 (dev.42)" };
				}

				assert.equal(program, "npm");

				if (argv[0] === "root") {
					return { status: 0, stdout: root + "\n" };
				}

				assert.deepEqual([...argv], ["install", "-g", "--fetch-retries=0", "@ruvodev/cli@1.0.1"]);
				calls.installs++;
				return { status: 0 };
			},
			/** 新しい起動役へ渡すときも、元の引数を落とさない。 */
			spawn(program: string, argv: string[], opts: { env: NodeJS.ProcessEnv }) {
				calls.launches++;
				calls.restarted = program === "/example/node";
				assert.deepEqual([...argv], calls.restarted ? [script, ...args] : args);

				if (calls.restarted) {
					assert.equal(opts.env.RUVO_NO_UPDATE, "1");
				} else if (development) {
					assert.equal(program, env.RUVO_BIN || devBinary);
					assert.equal(opts.env.RUVO_SOURCE, undefined);
				}

				return { on() {} };
			},
		},
		"node:fs": {
			existsSync: (path: string) => development && path === "/example/.ruvo/dev-build",
			statSync: (path: string) => ({ isFile: () => development && path === devBinary }),
			openSync: (path: string) => path === devBinary ? 3 : unexpected(),
			readSync: () => 2, closeSync: () => {}, readFileSync: unexpected,
			realpathSync: (name: string) => name,
		},
		"node:module": { createRequire: () => require },
		"node:os": { homedir: () => "/example" },
		"node:path": { delimiter: ":", dirname: posix.dirname, join: posix.join, sep: "/" },
		"node:url": { fileURLToPath: (url: string) => new URL(url).pathname },
	};
	const context = createContext({
		Buffer,
		process: {
			platform: "linux", arch: "x64", execPath: "/example/node", argv: ["node", script, ...args],
			env: { RUVO_LANG: "en", ...env }, on() {}, exit: unexpected, stderr: { write() {} },
		},
		/** 外に問い合わせず、次の版を返す。 */
		async fetch() {
			calls.requests++;
			return { ok: true, json: async () => ({ version: "1.0.1" }) };
		},
		AbortSignal: { timeout: () => undefined },
	});
	const entry = new SourceTextModule(launcher, {
		context,
		initializeImportMeta: (meta) => { meta.url = "file://" + script; },
	});

	await entry.link((id) => {
		const exports = modules[id];

		assert(exports, id);
		return new SyntheticModule(Object.keys(exports), function () {
			for (const [key, value] of Object.entries(exports)) {
				this.setExport(key, value);
			}
		}, { context });
	});
	await entry.evaluate();

	return calls;
}

const updated = { requests: 1, installs: 1, launches: 1, restarted: true };
const skipped = { requests: 0, installs: 0, launches: 1, restarted: false };

for (const args of [
	["update"], ["--package-manager", "npm", "update"], ["update", "--package-manager", "npm"],
	["--yes", "--package-manager=pnpm", "update"], ["--source", "update", "check"],
]) {
	assert.deepEqual(await invoke(args), updated, args.join(" "));
}

for (const args of [
	["update", "-h"], ["update", "--help"], ["upgrade", "--help"], ["dev", "--help"],
	["update", "--json"], ["check", "--frozen"], ["--source", "update", "version"],
	["--version"], ["--help", "update"],
]) {
	assert.deepEqual(await invoke(args), skipped, args.join(" "));
}

assert.deepEqual(await invoke(["update"], { RUVO_NO_UPDATE: "1" }), skipped);
for (const args of [["update"], ["upgrade"], ["--package-manager", "npm", "update"], ["update", "--help"]]) {
	assert.deepEqual(await invoke(args, {}, true), skipped, args.join(" "));
}
assert.deepEqual(await invoke(["update"], { RUVO_BIN: "/custom/ruvo" }, true), skipped);
const main = readFileSync(new URL("../crates/ruvo-cli/src/main.rs", import.meta.url), "utf8");

assert(main.includes("upgrade::before_update(&source)"), "本体が update の前に自分を更新しません");
console.log("CLI 更新の引数、ヘルプ、再起動の検証が通りました");
