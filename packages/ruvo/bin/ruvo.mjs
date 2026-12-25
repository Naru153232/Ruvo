#!/usr/bin/env node
// npm の `ruvo` コマンド。Rust で作った本体を探して、引数と入出力をそのまま渡す。
// 公開した package は node_modules に入り型を除去できないため、ここだけ JavaScript で書く。

import { spawn } from "node:child_process";
import { closeSync, openSync, readSync, realpathSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import { delimiter, dirname, join } from "node:path";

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

const binary = findBinary();

if (!binary) {
	explain();
	process.exit(1);
}

const child = spawn(binary, process.argv.slice(2), { stdio: "inherit", env: environment(binary) });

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
