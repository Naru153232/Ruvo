#!/usr/bin/env node
// npm の `ruvo` コマンド。Rust で作った本体を探して、引数と入出力をそのまま渡す。
// 公開した package は node_modules に入り型を除去できないため、ここだけ JavaScript で書く。

import { spawn, spawnSync } from "node:child_process";
import { closeSync, openSync, readFileSync, readSync, realpathSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import { homedir } from "node:os";
import { delimiter, dirname, join, sep } from "node:path";
import { fileURLToPath } from "node:url";

/** 先頭が `#!` のファイル（この起動役や npm の代理スクリプト）を本体と取り違えないようにする。 */
function isNative(path) {
	try {
		const real = realpathSync(path);

		if (!statSync(real).isFile()) {
			return false;
		}

		const head = Buffer.alloc(2);
		const file = openSync(real, "r");

		try {
			readSync(file, head, 0, 2, 0);
		} finally {
			closeSync(file);
		}

		return head.toString() !== "#!";
	} catch {
		return false;
	}
}

/** この OS と CPU 向けの本体を持つ npm パッケージから探す。 */
function packagedBinary() {
	const name = process.platform === "win32" ? "ruvo.exe" : "ruvo";

	try {
		return createRequire(import.meta.url).resolve(`@ruvodev/cli-${process.platform}-${process.arch}/bin/${name}`);
	} catch {
		return undefined;
	}
}

/** npm で入れた本体には、同じ版のソースのパッケージを `RUVO_SOURCE` として渡す。 */
function environment(binary) {
	if (process.env.RUVO_SOURCE || binary !== packagedBinary()) {
		return process.env;
	}

	try {
		const manifest = createRequire(import.meta.url).resolve("@ruvodev/source/package.json");

		return { ...process.env, RUVO_SOURCE: dirname(manifest) };
	} catch {
		return process.env;
	}
}

/** `RUVO_BIN`、npm で入れた本体、PATH の順で探す。 */
function findBinary() {
	if (process.env.RUVO_BIN) {
		return process.env.RUVO_BIN;
	}

	const packaged = packagedBinary();

	if (packaged) {
		return packaged;
	}

	const name = process.platform === "win32" ? "ruvo.exe" : "ruvo";

	return (process.env.PATH ?? "")
		.split(delimiter)
		.filter(Boolean)
		.map((directory) => join(directory, name))
		.find(isNative);
}

/** 本体が見つからないときの案内。 */
function explain() {
	console.error(
		[
			"Ruvo の CLI 本体が見つかりません。",
			"Ruvo のソースで `cargo install --locked --path crates/ruvo-cli` を実行するか、",
			"RUVO_BIN に本体の場所を指定してください。",
		].join("\n"),
	);
}

/** 実行の前に新しい版を調べるコマンド。 */
const UPDATING = ["dev", "build", "check", "lint", "test", "setup"];

/** CLI の表示言語が日本語かを調べる。指定、保存した選択、端末の言語の順。 */
function japanese() {
	let language = process.env.RUVO_LANG;

	if (!language) {
		try {
			const home = process.env.RUVO_HOME || join(homedir(), ".ruvo");

			language = readFileSync(join(home, "language"), "utf8").trim();
		} catch {
			language = undefined;
		}
	}

	if (!language || language === "auto") {
		language = process.env.LC_ALL || process.env.LANG || Intl.DateTimeFormat().resolvedOptions().locale;
	}

	return language.startsWith("ja");
}

/** `x.y.z` の版が新しいかを調べる。 */
function newer(latest, current) {
	const [a, b] = [latest, current].map((version) => version.split(".").map(Number));

	for (let index = 0; index < 3; index += 1) {
		if (a[index] !== b[index]) {
			return a[index] > b[index];
		}
	}

	return false;
}

/** npm の公開先にある最新の版。オフラインや遅い回線では待たずに諦める。 */
async function latestVersion() {
	const registry = (process.env.npm_config_registry || "https://registry.npmjs.org/").replace(/\/?$/, "/");

	try {
		const response = await fetch(`${registry}@ruvodev%2fcli/latest`, { signal: AbortSignal.timeout(1500) });
		const { version } = await response.json();

		return /^\d+\.\d+\.\d+$/.test(version) ? version : undefined;
	} catch {
		return undefined;
	}
}

/** `npm install -g` で入れた起動役かを調べる。 */
function installedGlobally(npm, shell) {
	const result = spawnSync(npm, ["root", "-g"], { encoding: "utf8", shell });

	if (result.status !== 0) {
		return false;
	}

	try {
		const root = realpathSync(result.stdout.trim());

		return realpathSync(fileURLToPath(import.meta.url)).startsWith(root + sep);
	} catch {
		return false;
	}
}

/**
 * npm に新しい CLI があれば入れる。入れたら true。
 * 本体を起動する前に行うので、実行中のファイルは置き換えない。
 */
async function update(args) {
	const skip =
		!UPDATING.includes(args.find((argument) => !argument.startsWith("-"))) ||
		args.includes("--json") ||
		args.includes("--frozen") ||
		["CI", "RUVO_NO_UPDATE", "RUVO_NO_INSTALL", "RUVO_BIN", "RUVO_SOURCE"].some((name) => process.env[name]) ||
		!packagedBinary();

	if (skip) {
		return false;
	}

	const current = createRequire(import.meta.url)("../package.json").version;
	const latest = await latestVersion();

	if (!latest || !newer(latest, current)) {
		return false;
	}

	// Windows の npm は .cmd なのでシェルを通す。版は数字と点だけであることを確かめてある。
	const shell = process.platform === "win32";
	const npm = shell ? "npm.cmd" : "npm";
	const command = `npm install -g @ruvodev/cli@${latest}`;

	if (!installedGlobally(npm, shell)) {
		console.error(
			japanese()
				? `ruvo ${latest} が公開されています。更新するには、入れたときの方法で @ruvodev/cli を更新してください。`
				: `ruvo ${latest} is available. Update @ruvodev/cli the way you installed it.`,
		);
		return false;
	}

	console.error(japanese() ? `ruvo を ${latest} に更新しています` : `Updating ruvo to ${latest}`);

	const result = spawnSync(npm, ["install", "-g", `@ruvodev/cli@${latest}`, "--fetch-retries=0"], {
		stdio: ["ignore", 2, 2],
		shell,
	});

	if (result.status !== 0) {
		console.error(
			japanese()
				? `更新できませんでした。今の版で続けます。手動で更新するには ${command}`
				: `Could not update. Continuing with this version. To update manually: ${command}`,
		);
		return false;
	}

	return true;
}

const args = process.argv.slice(2);
const updated = await update(args);
const binary = updated ? undefined : findBinary();

if (!updated && !binary) {
	explain();
	process.exit(1);
}

// 更新した後は、新しい版の起動役から起動し直す。
const child = updated
	? spawn(process.execPath, [fileURLToPath(import.meta.url), ...args], {
			stdio: "inherit",
			env: { ...process.env, RUVO_NO_UPDATE: "1" },
		})
	: spawn(binary, args, { stdio: "inherit", env: environment(binary) });

// Ctrl+C は子にも届くので、親は子の終了を待つ。
process.on("SIGINT", () => {});
process.on("SIGTERM", () => child.kill("SIGTERM"));

child.on("error", () => {
	explain();
	process.exit(1);
});

child.on("exit", (code) => {
	process.exit(code ?? 1);
});
