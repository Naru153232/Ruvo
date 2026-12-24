#!/usr/bin/env node
// npm の `velix` コマンド。Rust で作った本体を探して、引数と入出力をそのまま渡す。
// 公開した package は node_modules に入り型を除去できないため、ここだけ JavaScript で書く。

import { spawn } from "node:child_process";
import { closeSync, openSync, readSync, realpathSync, statSync } from "node:fs";
import { delimiter, join } from "node:path";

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

/** `VELIX_BIN`、次に PATH の順で本体を探す。 */
function findBinary() {
	if (process.env.VELIX_BIN) {
		return process.env.VELIX_BIN;
	}

	const name = process.platform === "win32" ? "velix.exe" : "velix";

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
			"Velix の CLI 本体が見つかりません。",
			"Velix のソースで `cargo install --locked --path crates/velix-cli` を実行するか、",
			"VELIX_BIN に本体の場所を指定してください。",
		].join("\n"),
	);
}

const binary = findBinary();

if (!binary) {
	explain();
	process.exit(1);
}

const child = spawn(binary, process.argv.slice(2), { stdio: "inherit" });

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
