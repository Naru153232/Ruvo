/**
 * `@ruvodev/core`、`@ruvodev/cli`、実行した PC 向けの本体を npm に公開する。
 * `--dry-run` を付けると、公開せずに中身だけを表示する。
 */
import { spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url)).replace(/[\\/]$/, "");
const source = join(root, "packages/ruvo");
const extra = process.argv.includes("--dry-run") ? ["--dry-run"] : [];
const executable = process.platform === "win32" ? "ruvo.exe" : "ruvo";
const platform = `@ruvodev/cli-${process.platform}-${process.arch}`;

/** コマンドを実行し、失敗したら例外にする。 */
function run(cwd: string, command: string, args: string[], env: NodeJS.ProcessEnv = process.env): void {
	// Windows の npm は .cmd なのでシェルを通す。引数は固定の文字列だけを渡す。
	const shell = process.platform === "win32" && command === "npm";
	const result = spawnSync(command, args, { cwd, env, stdio: "inherit", shell });

	if (result.status !== 0) {
		throw new Error(`${command} ${args.join(" ")} が失敗しました`);
	}
}

/**
 * 配布用の本体を作る。ビルドした PC のフォルダー名（利用者名）が入らないことを確かめる。
 */
function buildBinary(): string {
	const env = {
		...process.env,
		RUVO_DISTRIBUTION: "1",
		// 後の指定が優先されるので、リポジトリを最後に置く。
		RUSTFLAGS: `--remap-path-prefix=${homedir()}=/home --remap-path-prefix=${root}=/ruvo`,
		CFLAGS: `-ffile-prefix-map=${homedir()}=/home`,
		CARGO_TARGET_DIR: join(root, "target/npm"),
	};

	run(root, "cargo", ["build", "--release", "--locked", "-p", "ruvo-cli"], env);

	const binary = join(root, "target/npm/release", executable);

	if (readFileSync(binary).includes(homedir())) {
		throw new Error("本体にホームフォルダーの場所が残っています。公開を中止します");
	}

	return binary;
}

const base = JSON.parse(readFileSync(join(source, "package.json"), "utf8"));
const common = {
	version: base.version as string,
	license: base.license as string,
	publishConfig: base.publishConfig,
};

/** package.json と LICENSE を置いた公開用のフォルダーを作る。 */
function stage(work: string, folder: string, manifest: object): string {
	const directory = join(work, folder);

	mkdirSync(directory);
	writeFileSync(join(directory, "package.json"), `${JSON.stringify({ ...common, ...manifest }, null, "\t")}\n`);
	copyFileSync(join(source, "LICENSE"), join(directory, "LICENSE"));

	return directory;
}

const binary = buildBinary();
const work = mkdtempSync(join(tmpdir(), "ruvo-publish-"));

try {
	const host = stage(work, "host", {
		name: platform,
		description: "Ruvo CLI binary",
		os: [process.platform],
		cpu: [process.arch],
		files: ["bin"],
	});

	mkdirSync(join(host, "bin"));
	copyFileSync(binary, join(host, "bin", executable));
	chmodSync(join(host, "bin", executable), 0o755);

	const cli = stage(work, "cli", {
		name: "@ruvodev/cli",
		description: "Ruvo CLI",
		type: "module",
		engines: base.engines,
		bin: { ruvo: "bin/ruvo.mjs" },
		files: ["bin"],
		optionalDependencies: { [platform]: base.version },
	});

	cpSync(join(source, "bin"), join(cli, "bin"), { recursive: true });
	copyFileSync(join(root, "packages/cli-README.md"), join(cli, "README.md"));

	const { bin: _bin, scripts: _scripts, devDependencies: _dev, exports, ...rest } = base;
	const { "./bin/ruvo.mjs": _launcher, ...modules } = exports;
	const core = stage(work, "core", { ...rest, name: "@ruvodev/core", files: ["src"], exports: modules });

	cpSync(join(source, "src"), join(core, "src"), { recursive: true });
	copyFileSync(join(source, "README.md"), join(core, "README.md"));

	// 依存される側から順に公開する。
	for (const directory of [host, cli, core]) {
		run(directory, "npm", ["publish", "--access", "public", ...extra]);
	}
} finally {
	rmSync(work, { recursive: true, force: true });
}
