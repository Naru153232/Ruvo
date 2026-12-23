/**
 * 同梱版の macOS カウンターを単独で起動し、入力のない間の RSS と CPU を観測する。
 * 対象は引数で指定した .app 内のプロセスだけとし、測定後に終了する。
 */
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { once } from "node:events";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

assert.equal(process.platform, "darwin");
const app = resolve(process.argv[2] ?? "dist/macos/Velix.app");
const file = join(app, "Contents/MacOS/velix-shell-macos");
const repeat = 20;
const processApp = spawn(file, [], { stdio: ["ignore", "ignore", "inherit"] });
await once(processApp, "spawn");

/** 観測値は並べ替えたコピーから集計する。 */
function summarize(points) {
	const sorted = [...points].sort((a, b) => a - b);

	return {
		mean: points.reduce((sum, value) => sum + value, 0) / repeat,
		median: (sorted[repeat / 2 - 1] + sorted[repeat / 2]) / 2,
		p95: sorted[Math.ceil(repeat * 0.95) - 1],
		peak: sorted.at(-1),
	};
}

/** プロセスが生きている間だけ指定した PID の統計を取得する。 */
function observe() {
	assert.equal(processApp.exitCode, null);
	assert.equal(processApp.signalCode, null);
	const args = ["-p", String(processApp.pid), "-o", "rss=,%cpu="];
	const env = { ...process.env, LC_ALL: "C" };
	const output = execFileSync("ps", args, { encoding: "utf8", env });
	const [rss, cpu] = output.trim().split(/\s+/).map(Number);

	assert(rss > 0 && cpu >= 0);
	return { rss, cpu };
}

/** 共有ページを含む RSS と区別するため、OS による物理メモリの集計も一度取得する。 */
function footprint() {
	const args = ["-p", String(processApp.pid), "-f", "bytes"];
	const report = execFileSync("footprint", args, { encoding: "utf8" });
	const match = report.match(/phys_footprint:\s+(\d+) B/);

	if (!match) {
		throw new Error("物理メモリの集計を読み取れません");
	}

	return Number(match[1]);
}

try {
	await delay(5000);
	const footprintBytes = footprint();
	const samples = [];

	for (let i = 0; i < repeat; i++) {
		await delay(1000);
		samples.push(observe());
	}

	console.log(JSON.stringify({
		name: "macos-idle", repeat, footprintBytes, rssKiB: summarize(samples.map(s => s.rss)),
		cpuPercent: summarize(samples.map(s => s.cpu)),
	}));
} finally {
	if (processApp.exitCode === null && processApp.signalCode === null) {
		const exited = once(processApp, "exit");

		processApp.kill("SIGTERM");
		await exited;
	}
}
