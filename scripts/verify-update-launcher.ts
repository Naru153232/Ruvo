/**
 * 起動役の引数判定を実行して確かめる。通信、導入、CLI の起動はすべて代役を使う。
 * node --experimental-strip-types scripts/verify-update-launcher.ts
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { posix, win32 } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

// Node.js 22 と 24 では、モジュールを隔離して実行する機能の有効化が必要。
if (!process.execArgv.includes("--experimental-vm-modules")) {
	execFileSync(process.execPath, [
		"--experimental-vm-modules", "--experimental-strip-types", fileURLToPath(import.meta.url),
	], { stdio: "inherit" });
	process.exit(0);
}

const { createContext, SourceTextModule, SyntheticModule } = await import("node:vm");
const launcher = readFileSync(new URL("../packages/ruvo/bin/ruvo.mjs", import.meta.url), "utf8");
const project = readFileSync(new URL("../packages/ruvo/bin/project.mjs", import.meta.url), "utf8");

/** 依存の宣言、管理する道具、導入後の結果を指定したアプリの代役。 */
type Local = {
	manifest: object;
	tool?: string;
	lock?: string;
	result?: "failed" | "unchanged" | "missing";
	linked?: boolean;
};

/** 依存種別、版の範囲、導入先を変えないための引数を確認する。 */
function verifyInstall(local: Local, program: string, args: string[]): void {
	const field = "devDependencies" in local.manifest ? "devDependencies" : "dependencies";
	const manifest = local.manifest as Record<string, Record<string, string>>;
	const spec = manifest[field]["@ruvodev/cli"];
	const long = program === "npm" || program === "pnpm";

	assert.equal(program, local.tool ?? "npm");
	assert(!args.includes("-g"));
	assert.equal(args.includes("--ignore-scripts"), program !== "yarn");

	if ((spec === "*" || spec === "latest") && program !== "yarn") {
		assert.equal(args[0], "update");
		assert.equal(args.at(-1), "@ruvodev/cli");
		assert.equal(args.includes("--no-save"), program === "pnpm");
		return;
	}

	const prefix = program === "npm" ? "" : spec.match(/^[~^]/)?.[0] ?? "";

	assert.equal(args[0], program === "npm" ? "install" : "add");
	assert.equal(args.at(-1), `@ruvodev/cli@${prefix}1.0.1`);
	assert.equal(args.includes(long ? "--save-dev" : "--dev"), field === "devDependencies");
	assert.equal(args.includes(long ? "--save-exact" : "--exact"), /^\d/.test(spec));
	assert.equal(args.includes("--save-prefix=~"), program === "npm" && spec.startsWith("~"));
}

/** 予想していないファイル操作やプロセスの終了があれば失敗させる。 */
function unexpected(): never {
	throw new Error("起動役が予期しない操作を要求しました");
}

/** グローバルまたはアプリ内の起動役を、公開先と端末を変えて検査する。 */
async function invoke(
	args: string[], env: Record<string, string> = {}, development = false,
	latest = "1.0.1", root = "/example/lib/node_modules", local?: Local,
) {
	const windows = /^[A-Z]:/i.test(root);
	const paths = windows ? win32 : posix;
	const home = windows ? "C:\\example" : "/example";
	const app = paths.join(home, "my app");
	const direct = paths.join(app, "node_modules/@ruvodev/cli/bin/ruvo.mjs");
	const store = paths.join(app, "node_modules/.pnpm");
	const suffix = "node_modules/@ruvodev/cli/bin/ruvo.mjs";
	const script = !local || local.linked
		? paths.join(root, "@ruvodev/cli/bin/ruvo.mjs") : paths.join(store, "old", suffix);
	let linked = script;
	let present = "1.0.0";
	const cargo = env.CARGO_INSTALL_ROOT ?? env.CARGO_HOME ?? paths.join(home, ".cargo");
	const devBinary = paths.join(cargo, "bin", windows ? "ruvo.exe" : "ruvo");
	const calls = { requests: 0, installs: 0, launches: 0, restarted: false };
	const messages: string[] = [];
	const exit = new Error("process.exit");
	let status: number | undefined;
	let consolidated = 0;
	let roots = 0;
	const require = Object.assign(() => ({ version: "1.0.0" }), {
		resolve: (name: string) => root + "/" + name,
	});
	/** Windows の実体には、起動時のドライブ表記が異なっても同じ文字列を返す。 */
	const real = (path: string) => path === direct && local ? linked : path.replace(/^c:/, "C:");
	const modules: Record<string, Record<string, unknown>> = {
		"node:child_process": {
			/** npm のグローバルディレクトリ照会と更新を記録する。 */
			spawnSync(program: string, argv: string[], opts: { env?: NodeJS.ProcessEnv; cwd?: string }) {
				if (development && program === devBinary) {
					assert.deepEqual([...argv], ["version"]);
					assert.equal(opts.env?.RUVO_NO_UPDATE, "1");
					assert.equal(opts.env?.RUVO_NO_CONSOLIDATE, "1");
					return { status: 0, stdout: "ruvo 1.0.0 (dev.42)" };
				}

				if (program === "/example/node") {
					assert.deepEqual([...argv], [script, "consolidate"]);
					consolidated++;
					return { status: 0 };
				}

				if (argv[0] === "root") {
					assert.equal(program, windows ? "npm.cmd" : "npm");
					roots++;
					return { status: 0, stdout: root + "\n" };
				}

				if (local) {
					verifyInstall(local, windows ? program.replace(/\.cmd$/, "") : program, argv);
					assert.equal(opts.cwd, app);
					assert.equal(opts.env?.npm_config_ignore_scripts, "true");
					assert.equal(opts.env?.YARN_ENABLE_SCRIPTS, "false");
					calls.installs++;

					if (local.result === "failed") {
						return { status: 1, stderr: "failure" };
					}

					if (local.result !== "unchanged") {
						present = latest;
						linked = local.result === "missing" ? "" : paths.join(store, "new", suffix);
					}

					return { status: 0 };
				}

				if (windows && root.includes("Yarn")) {
					assert.equal(program, "yarn.cmd");
					assert.deepEqual([...argv], ["global", "add", "@ruvodev/cli@1.0.1"]);
				} else {
					assert.equal(program, windows ? "npm.cmd" : "npm");
					assert.deepEqual([...argv], ["install", "-g", "--fetch-retries=0", "@ruvodev/cli@1.0.1"]);
				}
				calls.installs++;
				return { status: 0 };
			},
			/** 新しい起動役へ渡すときも、元の引数を落とさない。 */
			spawn(program: string, argv: string[], opts: { env: NodeJS.ProcessEnv }) {
				calls.launches++;
				calls.restarted = program === "/example/node";
				assert.deepEqual([...argv], calls.restarted ? [linked, ...args] : args);

				if (calls.restarted) {
					if (local) {
						assert.notEqual(linked, script);
					}

					assert.equal(opts.env.RUVO_NO_UPDATE, undefined);
					assert.equal(opts.env.RUVO_CLI_RESTARTED, "1");
				} else if (development) {
					assert.equal(program, env.RUVO_BIN || devBinary);
					assert.equal(opts.env.RUVO_SOURCE, undefined);
				} else {
					assert.equal(opts.env.RUVO_CLI_RESTARTED, undefined);
				}

				return { on() {} };
			},
		},
		"node:fs": {
			existsSync: (path: string) => (development && path === paths.join(home, ".ruvo/dev-build"))
				|| (!!local?.lock && path === paths.join(app, local.lock)),
			statSync: (path: string) => ({ isFile: () => development && path === devBinary }),
			openSync: (path: string) => path === devBinary ? 3 : unexpected(),
			readSync: () => 2, closeSync: () => {},
			/** パッケージ管理の道具が差し替えたファイルを返す。 */
			readFileSync(path: string) {
				if (local && path === paths.join(app, "package.json")) {
					return JSON.stringify(local.manifest);
				}

				if (local && linked && path === paths.resolve(paths.dirname(linked), "../package.json")) {
					return JSON.stringify({ name: "@ruvodev/cli", version: present });
				}

				return unexpected();
			},
			realpathSync: Object.assign((path: string) => windows ? unexpected() : real(path), { native: real }),
		},
		"node:module": { createRequire: () => require },
		"node:os": { homedir: () => home },
		"node:path": {
			delimiter: paths.delimiter, dirname: paths.dirname, join: paths.join, sep: paths.sep,
			resolve: (value: string) => paths.resolve(app, value),
		},
		"node:url": { fileURLToPath: (url: string) => fileURLToPath(url, { windows }) },
	};
	const context = createContext({
		Buffer,
		console: { error: (message: string) => messages.push(message), log() {} },
		process: {
			platform: windows ? "win32" : "linux", arch: "x64",
			execPath: "/example/node", argv: ["node", script, ...args],
			env: { RUVO_LANG: "en", ...env }, on() {}, stderr: { write() {} },
			/** 終了した後に本体を起動しないよう、評価をここで止める。 */
			exit(code: number) {
				status = code;
				throw exit;
			},
		},
		/** 外に問い合わせず、次の版を返す。 */
		async fetch() {
			calls.requests++;
			return { ok: true, json: async () => ({ version: latest }) };
		},
		AbortSignal: { timeout: () => undefined },
	});
	const entry = new SourceTextModule(launcher, {
		context,
		initializeImportMeta: (meta) => { meta.url = pathToFileURL(script, { windows }).href; },
	});

	await entry.link((id) => {
		if (id === "./project.mjs") {
			return new SourceTextModule(project, { context });
		}

		const exports = modules[id];

		assert(exports, id);
		return new SyntheticModule(Object.keys(exports), function () {
			for (const [key, value] of Object.entries(exports)) {
				this.setExport(key, value);
			}
		}, { context });
	});
	try {
		await entry.evaluate();
	} catch (error) {
		if (error !== exit) {
			throw error;
		}

		return { ...calls, status, messages, consolidated, roots };
	}

	return calls;
}

const updated = { requests: 1, installs: 1, launches: 1, restarted: true };
const skipped = { requests: 0, installs: 0, launches: 1, restarted: false };
const checked = { requests: 1, installs: 0, launches: 0, restarted: false, consolidated: 0, roots: 0 };

for (const folder of ["lib", "install/global", "pnpm/global", "yarn/global"]) {
	const root = `/example/${folder}/node_modules`;

	for (const latest of ["1.0.0", "0.9.9"]) {
		assert.deepEqual(await invoke(["upgrade"], { RUVO_LANG: "ja" }, false, latest, root), {
			...checked, status: 0, messages: ["ruvo 1.0.0 は最新です"],
		});
	}
}

assert.deepEqual(await invoke(["upgrade"]), {
	...checked, status: 0, installs: 1, roots: 1, consolidated: 1,
	messages: ["Updating ruvo to 1.0.1 with npm"],
});
assert.deepEqual(await invoke(["upgrade"], {}, false, ""), {
	...checked, status: 1, messages: ["Cannot check the latest version. Check your network."],
});

for (const args of [
	["dev", "ios"], ["dev", "ios", "android", "--root", "my app"], ["build", "web"], ["check"],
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

for (const key of ["CI", "RUVO_NO_UPDATE", "RUVO_NO_INSTALL", "RUVO_CLI_RESTARTED"]) {
	assert.deepEqual(await invoke(["dev", "ios"], { [key]: "1" }), skipped, key);
}

assert.deepEqual(await invoke(["dev", "ios"], {}, false, "1.0.0"), { ...skipped, requests: 1 });
assert.deepEqual(await invoke(["dev", "ios"], {}, false, ""), { ...skipped, requests: 1 });
assert.deepEqual(await invoke(["update"], { RUVO_NO_UPDATE: "1" }), skipped);
for (const args of [["update"], ["upgrade"], ["--package-manager", "npm", "update"], ["update", "--help"]]) {
	assert.deepEqual(await invoke(args, {}, true), skipped, args.join(" "));
}
assert.deepEqual(await invoke(["update"], { RUVO_BIN: "/custom/ruvo" }, true), skipped);

/** 閉じた仮想環境でプロジェクトの起動役だけを試す。 */
async function inApp(local: Local, args = ["check"], env = {}, latest = "1.0.1") {
	return invoke(args, env, false, latest, undefined, local);
}

const deps = { dependencies: { "@ruvodev/cli": "^1.0.0", other: "1.0.0" } };
const dev = { devDependencies: { "@ruvodev/cli": "1.0.0" } };
const unchanged = { ...skipped, requests: 1 };

const windowsRoot = "C:\\Users\\Example\\AppData\\Roaming\\npm\\node_modules";
const yarnRoot = "C:\\Users\\Example\\AppData\\Local\\Yarn\\Data\\global\\node_modules";
const cargoRoot = { CARGO_HOME: "C:\\cargo", CARGO_INSTALL_ROOT: "C:\\dev tools" };

assert.deepEqual(await invoke(["dev", "windows"], {}, false, "1.0.1", windowsRoot), updated);
assert.deepEqual(await invoke(["dev", "windows"], {}, false, "1.0.1", yarnRoot), updated);
assert.deepEqual(await invoke(["dev", "windows"], cargoRoot, true, "1.0.1", windowsRoot), skipped);
assert.deepEqual(await invoke(
	["build", "windows", "--root", "c:\\example\\my app"], {}, false, "1.0.1", windowsRoot, { manifest: dev },
), updated);

for (const manifest of [deps, dev]) {
	for (const [tool, lock] of [
		["npm", "package-lock.json"], ["bun", "bun.lock"], ["bun", "bun.lockb"],
		["pnpm", "pnpm-lock.yaml"], ["yarn", "yarn.lock"],
	]) {
		const local = { manifest, lock, tool };

		assert.deepEqual(await inApp(local, ["dev", "ios", "--root", "/example/my app"]), updated);
		assert.deepEqual(await inApp(local, ["update", "--root=."]), updated);
		assert.deepEqual(await inApp(local, ["check", "--root", "../other"]), unchanged);
	}
}

const pinned = { manifest: { ...dev, packageManager: "pnpm@10" }, lock: "bun.lock" };

assert.deepEqual(await inApp({ ...pinned, tool: "pnpm" }), updated);
assert.deepEqual(await inApp({ ...pinned, tool: "yarn" }, ["dev"], { RUVO_PACKAGE_MANAGER: "yarn" }), updated);
assert.deepEqual(await inApp({ ...pinned, tool: "npm" }, ["--package-manager=npm", "check"]), updated);
assert.deepEqual(await inApp({ ...pinned, tool: "bun" }, ["dev", "--package-manager", "bun"]), updated);
assert.deepEqual(await inApp({ manifest: deps, tool: "pnpm" }, ["test"], { npm_config_user_agent: "pnpm/9.0" }), updated);
assert.deepEqual(await inApp({ manifest: deps }, ["upgrade"]), {
	...checked, status: 0, installs: 1, messages: ["Updating ruvo to 1.0.1 with npm"],
});

for (const spec of ["latest", "*", "~1.0.0"]) {
	for (const tool of ["npm", "pnpm", "bun", "yarn"]) {
		const manifest = { packageManager: tool, dependencies: { "@ruvodev/cli": spec } };

		assert.deepEqual(await inApp({ manifest, tool }), updated);
	}
}

for (const spec of [
	"workspace:*", "file:../cli", "link:../cli", "portal:../cli", "npm:other@1.0.0",
	"https://example.invalid/cli.tgz", "beta", "1.0.0-dev.1", ">=1 <2", "1.2.3", {}, null,
]) {
	assert.deepEqual(await inApp({ manifest: { dependencies: { "@ruvodev/cli": spec } } }), unchanged);
}

for (const manifest of [
	{}, { ...dev, ...deps }, { ...dev, packageManager: "other@1" },
	{ ...dev, optionalDependencies: deps.dependencies }, { peerDependencies: deps.dependencies },
	{ ...dev, overrides: deps.dependencies }, { ...deps, resolutions: deps.dependencies },
	{ ...dev, pnpm: { overrides: deps.dependencies } },
]) {
	assert.deepEqual(await inApp({ manifest }), unchanged);
}

for (const args of [["dev", "--root"], ["dev", "--root", ".", "--root=."], ["--package-manager=other", "dev"]]) {
	assert.deepEqual(await inApp({ manifest: deps }, args), unchanged);
}

for (const result of ["failed", "unchanged", "missing"] as const) {
	assert.deepEqual(await inApp({ manifest: dev, result }), { ...unchanged, installs: 1 });
}

assert.deepEqual(await inApp({ manifest: deps, linked: true }), unchanged);
assert.deepEqual(await inApp({ manifest: deps }, ["check"], {}, "1.0.0"), unchanged);
assert.deepEqual(await inApp({ manifest: deps }, ["dev"], {}, "1.0.1-beta"), unchanged);

for (const key of ["CI", "RUVO_SOURCE", "RUVO_NO_INSTALL", "RUVO_NO_UPDATE", "RUVO_CLI_RESTARTED"]) {
	assert.deepEqual(await inApp({ manifest: dev }, ["dev"], { [key]: "1" }), skipped);
}

for (const option of ["--json", "--frozen", "--help", "-h"]) {
	assert.deepEqual(await inApp({ manifest: dev }, ["test", option]), skipped);
}

const main = readFileSync(new URL("../crates/ruvo-cli/src/main.rs", import.meta.url), "utf8");

assert(main.includes("upgrade::before_update(&source)"), "本体が update の前に自分を更新しません");
console.log("CLI 更新の引数、ヘルプ、再起動の検証が通りました");
