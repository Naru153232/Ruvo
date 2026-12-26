/**
 * 6 対象の配布用の構成について、通常の依存に開発用の接続が入らないことを確かめる。
 *
 * Cargo の依存の一覧だけを調べ、コンパイルも配布物の検査もしない。配布物の中身は
 * scripts/verify-packages.sh で調べる。アプリが選んだ通信や WebSocket の依存は、開発用の接続と
 * 区別して許す。
 * 実行例: node --experimental-strip-types scripts/verify-packaged-dependencies.ts
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

/** ホストのクレートと、配布に使うターゲット。 */
type Host = { crate: string; target: string };

const root = fileURLToPath(new URL("../", import.meta.url));
const hosts: Host[] = [
	{ crate: "ruvo-shell-web", target: "wasm32-unknown-unknown" },
	{ crate: "ruvo-shell-macos", target: "aarch64-apple-darwin" },
	{ crate: "ruvo-shell-ios", target: "aarch64-apple-ios" },
	{ crate: "ruvo-shell-android", target: "aarch64-linux-android" },
	{ crate: "ruvo-shell-windows", target: "x86_64-pc-windows-msvc" },
	{ crate: "ruvo-shell-linux", target: "x86_64-unknown-linux-gnu" },
];
/** 開発サーバーに接続し、コードを受け取るクレート。 */
const developmentClient = "ruvo-dev-client";

/** 指定した機能で実行時に入るクレートの名前。ビルド時だけの依存は含めない。 */
function runtimeCrates(host: Host, features: string[]): Set<string> {
	const output = execFileSync("cargo", [
		"tree", "--locked", "--edges", "normal", "--prefix", "none", "--format", "{p}",
		"--package", host.crate, "--target", host.target,
		"--no-default-features", "--features", features.join(","),
	], { cwd: root, encoding: "utf8", maxBuffer: 32 * 1024 * 1024 });

	return new Set(output.split("\n").filter(Boolean).map((line) => line.split(" ")[0]!));
}

/** Cargo.toml に書かれた機能のうち、配布版で選べるもの。 */
function selectable(crate: string): string[] {
	const manifest = readFileSync(`${root}crates/${crate}/Cargo.toml`, "utf8");
	const section = /^\[features\]\n([\s\S]*?)(?=^\[|(?![\s\S]))/m.exec(manifest);
	const names = [...(section?.[1] ?? "").matchAll(/^([\w-]+)\s*=/gm)].map((match) => match[1]!);

	return names.filter((name) => !["default", "development"].includes(name));
}

for (const host of hosts) {
	const features = selectable(host.crate);

	assert(features.includes("packaged"), host.crate + " に packaged がありません");

	const base = runtimeCrates(host, ["packaged"]);
	const all = runtimeCrates(host, features);

	assert(base.has(host.crate), host.crate + " の依存を読めません");

	for (const crates of [base, all]) {
		assert(!crates.has(developmentClient), host.crate + " の配布版に開発用の接続が入ります");
	}

	console.log(host.crate, "標準", base.size, "件、全機能", all.size, "件");
}

// 検査が名前の変更などで素通りしないように、開発版には入ることも確かめる。
for (const host of hosts.filter(({ crate }) => crate !== "ruvo-shell-web")) {
	const crates = runtimeCrates(host, ["development"]);

	assert(crates.has(developmentClient), host.crate + " の開発版で接続を確かめられません");
}

console.log("6 対象の配布用の構成に、開発用の接続がないことを確かめました");
