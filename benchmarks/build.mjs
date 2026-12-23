/**
 * macOS 上で専用の作業場所を使い、CLI、セットアップ、配布の初回と再実行を測る。
 * 開発者の Cargo キャッシュや Velix のキャッシュを消さない。
 */
import assert from "node:assert/strict";
import { spawn, execFileSync } from "node:child_process";
import { statSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { performance } from "node:perf_hooks";
import { once } from "node:events";

const scratch = mkdtempSync(join(tmpdir(), "velix-build-"));
const project = join(scratch, "counter");
const home = join(scratch, "home");
const target = join(scratch, "target");
const cli = join(target, "release", "velix");
const env = { ...process.env, VELIX_HOME: home, CARGO_TARGET_DIR: target };
const repeat = Number(process.env.VELIX_BENCH_COUNT ?? 5);
const platforms = process.argv.slice(2);
assert(Number.isSafeInteger(repeat) && repeat > 0 && repeat <= 100);
assert(platforms.length > 0 && platforms.every((p) => ["web", "macos", "ios", "android"].includes(p)));

/** 子孫の RSS を合算する。共有メモリが重複するため、実消費量の厳密な値にはならない。 */
function rss(pid) {
	const rows = execFileSync("ps", ["-axo", "pid=,ppid=,rss="], { encoding: "utf8" });
	const children = new Map();
	const memory = new Map();

	for (const row of rows.trim().split("\n")) {
		const [id, parent, value] = row.trim().split(/\s+/).map(Number);

		if (!children.has(parent)) {
			children.set(parent, []);
		}

		children.get(parent).push(id);
		memory.set(id, value);
	}

	let sum = 0;
	const pending = new Set([pid]);

	for (const parent of pending) {
		sum += memory.get(parent) ?? 0;

		for (const child of children.get(parent) ?? []) {
			pending.add(child);
		}
	}

	return sum;
}

/** 指定の作業場所でコマンドを 1 回実行する。100 ms ごとにプロセスツリーを観測する。 */
async function run(command, args) {
	const started = performance.now();
	const child = spawn(command, args, { env, stdio: ["ignore", "pipe", "inherit"] });
	let result = "";

	child.stdout.setEncoding("utf8").on("data", (chunk) => { result += chunk; });
	let peakKiB = 0;
	const timer = setInterval(() => { peakKiB = Math.max(peakKiB, rss(child.pid)); }, 100);

	try {
		const [code] = await once(child, "close");
		const ms = performance.now() - started;

		assert.equal(code, 0, result);
		return { ms, peakKiB, result };
	} finally {
		clearInterval(timer);
	}
}

/** 専用の作業場所が占めるブロック数を KiB で取得する。 */
function diskKiB(path) {
	return Number.parseInt(execFileSync("du", ["-sk", path], { encoding: "utf8" }), 10);
}

/** 初回 1 件とキャッシュ利用時の複数回を混ぜずに集計する。 */
async function measure(name, command, args) {
	const first = await run(command, args);
	const times = [];

	for (let i = 0; i < repeat; i++) {
		const { ms } = await run(command, args);

		times.push(ms);
	}

	times.sort((a, b) => a - b);
	const output = first.result.match(/（(\d+) バイト）/);
	const bytes = output ? Number(output[1]) : name === "cli" ? statSync(cli).size : undefined;

	console.log(JSON.stringify({
		name, bytes, firstMs: first.ms, firstPeakRssKiB: first.peakKiB || null,
		scratchKiB: diskKiB(scratch), repeat,
		warmMeanMs: times.reduce((a, b) => a + b) / repeat,
		warmMedianMs: (times[Math.floor((repeat - 1) / 2)] + times[Math.floor(repeat / 2)]) / 2,
		warmP95Ms: times[Math.ceil(repeat * 0.95) - 1],
	}));
}

try {
	await measure("cli", "cargo", ["build", "--release", "--locked", "-p", "velix-cli"]);
	execFileSync(cli, ["create", project], { env });

	for (const host of platforms) {
		await measure("setup-" + host, cli, ["setup", host]);
	}

	for (const mode of ["balanced", "size"]) {
		for (const host of platforms) {
			await measure(mode + "-" + host, cli, ["build", host, "--root", project, "--optimize", mode]);
		}
	}

	console.log(JSON.stringify({
		name: "cache", enginesKiB: diskKiB(join(home, "engines")), homeKiB: diskKiB(home),
		cargoKiB: diskKiB(target), finalScratchKiB: diskKiB(scratch),
	}));
} finally {
	rmSync(scratch, { recursive: true, force: true });
}
