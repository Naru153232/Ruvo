/**
 * `@ruvodev/core`、`@ruvodev/cli`、`@ruvodev/source`（Rust のソース）、各 OS と CPU 向けの本体を npm に公開する。
 * `--dry-run` を付けると、公開せずに中身だけを表示する。
 * 最初に空のアプリを作って `ruvo check` を実行し、失敗したら公開しない。
 *
 * Mac で実行すると 6 種類すべてを作る。先に `brew install zig` と
 * `cargo install --locked cargo-zigbuild` が必要。公開済みの版は飛ばすので、途中からやり直せる。
 */
import { spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { checkNewApp } from "./lib/app-check.ts";
import { notifyCliMirror } from "./lib/notify-cli-mirror.ts";

const root = fileURLToPath(new URL("..", import.meta.url)).replace(/[\\/]$/, "");
const source = join(root, "packages/ruvo");
const extra = process.argv.includes("--dry-run") ? ["--dry-run"] : [];

/** 配る本体の一覧。Linux は配布元を問わず動くように musl で静的につなぐ。 */
const targets = [
	{ os: "darwin", cpu: "arm64", triple: "aarch64-apple-darwin" },
	{ os: "darwin", cpu: "x64", triple: "x86_64-apple-darwin" },
	{ os: "linux", cpu: "x64", triple: "x86_64-unknown-linux-musl" },
	{ os: "linux", cpu: "arm64", triple: "aarch64-unknown-linux-musl" },
	{ os: "win32", cpu: "x64", triple: "x86_64-pc-windows-gnullvm" },
	{ os: "win32", cpu: "arm64", triple: "aarch64-pc-windows-gnullvm" },
];
type Target = (typeof targets)[number];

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
 * Apple 以外は zig をリンカーにするので、追加の費用や別の PC は要らない。
 */
function buildBinary(target: Target): string {
	const env = {
		...process.env,
		RUVO_DISTRIBUTION: "1",
		// 後の指定が優先されるので、リポジトリを最後に置く。
		RUSTFLAGS: `--remap-path-prefix=${homedir()}=/home --remap-path-prefix=${root}=/ruvo`,
		CARGO_TARGET_DIR: join(root, "target/npm"),
	};
	const build = target.os === "darwin" ? "build" : "zigbuild";

	run(root, "cargo", [build, "--release", "--locked", "-p", "ruvo-cli", "--target", target.triple], env);

	const binary = join(root, "target/npm", target.triple, "release", executable(target));

	if (readFileSync(binary).includes(homedir())) {
		throw new Error("本体にホームフォルダーの場所が残っています。公開を中止します");
	}

	return binary;
}

/** OS ごとの本体のファイル名。 */
function executable(target: Target): string {
	return target.os === "win32" ? "ruvo.exe" : "ruvo";
}

/** 同じ版がすでに公開されているか調べる。 */
function published(name: string, version: string): boolean {
	const shell = process.platform === "win32";
	const result = spawnSync("npm", ["view", `${name}@${version}`, "version"], { encoding: "utf8", shell });

	return result.status === 0 && result.stdout.trim() === version;
}

/**
 * ホストのビルドに使うソースを写す。git で管理しているファイルだけなので、
 * 手元の成果物や秘密の設定は入らない。テストは試験用の素材を含むので入れない。
 */
function copySource(directory: string): void {
	const paths = [
		"Cargo.toml",
		"Cargo.lock",
		"rust-toolchain.toml",
		"crates",
		"packages/ruvo/package.json",
		"packages/ruvo/src",
		"docs/ai-guide.md",
		"examples/counter/tsconfig.json",
	];
	const listed = spawnSync("git", ["ls-files", "-z", "--", ...paths], { cwd: root, encoding: "utf8" });

	if (listed.status !== 0) {
		throw new Error("git ls-files が失敗しました");
	}

	for (const file of listed.stdout.split("\0")) {
		if (file === "" || /^crates\/[^/]+\/tests\//.test(file)) {
			continue;
		}

		mkdirSync(dirname(join(directory, file)), { recursive: true });
		copyFileSync(join(root, file), join(directory, file));
	}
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

/** README を持たないパッケージ向けに、npm のページに出す英語の説明を書く。 */
function writeReadme(directory: string, name: string, summary: string): void {
	const lines = [
		`# ${name}`,
		"",
		summary,
		"",
		"You don't need to install this package yourself. It is installed together with the Ruvo CLI:",
		"",
		"```sh",
		"npm install -g @ruvodev/cli",
		"```",
		"",
		"See [ruvodev.com](https://ruvodev.com) for guides.",
		"",
	];

	writeFileSync(join(directory, "README.md"), lines.join("\n"));
}

if (process.platform !== "darwin") {
	throw new Error("Apple 向けの本体も作るため、Mac で実行してください");
}

// 時間のかかる本体のビルドより先に調べる。失敗したら何も公開しない。
checkNewApp(root);

run(root, "rustup", ["target", "add", ...targets.map((target) => target.triple)]);

const binaries = targets.map((target) => ({ target, binary: buildBinary(target) }));
const work = mkdtempSync(join(tmpdir(), "ruvo-publish-"));

try {
	const hosts = binaries.map(({ target, binary }) => {
		const host = stage(work, `${target.os}-${target.cpu}`, {
			name: `@ruvodev/cli-${target.os}-${target.cpu}`,
			description: `Ruvo CLI binary for ${target.os} ${target.cpu}`,
			os: [target.os],
			cpu: [target.cpu],
			files: ["bin"],
			// yarn の PnP は zip のままだと本体を起動できないので、展開させる。
			preferUnplugged: true,
		});

		mkdirSync(join(host, "bin"));
		copyFileSync(binary, join(host, "bin", executable(target)));
		chmodSync(join(host, "bin", executable(target)), 0o755);
		writeReadme(
			host,
			`@ruvodev/cli-${target.os}-${target.cpu}`,
			`The prebuilt Ruvo CLI binary for ${target.os} ${target.cpu}.`,
		);

		return host;
	});

	const sources = stage(work, "source", {
		name: "@ruvodev/source",
		description: "Ruvo source used to build app hosts",
		files: ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "crates", "packages", "docs", "examples"],
		preferUnplugged: true,
	});

	copySource(sources);
	writeReadme(sources, "@ruvodev/source", "The Rust and SDK source that Ruvo uses to build app hosts.");

	const cli = stage(work, "cli", {
		name: "@ruvodev/cli",
		description: "Ruvo CLI",
		type: "module",
		engines: base.engines,
		bin: { ruvo: "bin/ruvo.mjs" },
		preferUnplugged: true,
		files: ["bin"],
		dependencies: { "@ruvodev/source": base.version },
		optionalDependencies: Object.fromEntries(
			targets.map((target) => [`@ruvodev/cli-${target.os}-${target.cpu}`, base.version]),
		),
	});

	cpSync(join(source, "bin"), join(cli, "bin"), { recursive: true });
	copyFileSync(join(root, "packages/cli-README.md"), join(cli, "README.md"));

	const { bin: _bin, scripts: _scripts, devDependencies: _dev, exports, ...rest } = base;
	const { "./bin/ruvo.mjs": _launcher, ...modules } = exports;
	const core = stage(work, "core", { ...rest, name: "@ruvodev/core", files: ["src"], exports: modules });

	cpSync(join(source, "src"), join(core, "src"), { recursive: true });
	copyFileSync(join(source, "README.md"), join(core, "README.md"));

	// 依存される側から順に公開する。`ruvo init` は CLI と同じ版の SDK を書くので、SDK も CLI より先に出す。
	for (const directory of [sources, core, ...hosts, cli]) {
		const { name } = JSON.parse(readFileSync(join(directory, "package.json"), "utf8"));

		if (extra.length === 0 && published(name, base.version)) {
			console.log(`${name}@${base.version} は公開済みです`);
			continue;
		}

		run(directory, "npm", ["publish", "--access", "public", ...extra]);
	}
} finally {
	rmSync(work, { recursive: true, force: true });
}

// すべての公開が成功した後だけ通知する。通知に失敗しても再公開は不要。
if (!notifyCliMirror(extra.length !== 0)) {
	console.warn("npm の公開は完了しました。Ruvo-cli の Actions で同期状況を確認してください。");
}
