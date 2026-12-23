/**
 * 専用エミュレーターにインストール済みのカウンターを停止、起動して TotalTime を測る。
 * APK のインストール、データの削除、端末設定の変更は行わない。
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { setTimeout as delay } from "node:timers/promises";

const [serial, mode] = process.argv.slice(2);
assert(/^emulator-\d+$/.test(serial), "計測専用のエミュレーターを指定してください");
assert(["balanced", "size", "speed"].includes(mode), "ビルド時に選んだ最適化名が必要です");
const app = "dev.velix.app.local";
const adb = process.env.ADB || "adb";
const repeat = Number(process.env.VELIX_BENCH_COUNT ?? 30);
assert(Number.isSafeInteger(repeat) && repeat >= 2 && repeat <= 1000);

/** adb の対象は指定した仮想端末だけに固定する。 */
function shell(...args) {
	return execFileSync(adb, ["-s", serial, "shell", ...args], { encoding: "utf8", timeout: 30000 });
}

assert.equal(shell("getprop", "ro.kernel.qemu").trim(), "1", "仮想端末を確認できません");
assert.match(shell("pm", "path", app), /^package:/);
const samples = [];
let firstMs;

for (let i = 0; i <= repeat; i++) {
	const output = shell("am", "start", "-W", "-S", "-n", app + "/dev.velix.shell.MainActivity");

	assert.match(output, /^Status: ok\s*$/m);
	assert.match(output, /^LaunchState: COLD\s*$/m);
	assert.match(output, /^Activity: dev\.velix\.app\.local\/dev\.velix\.shell\.MainActivity\s*$/m);
	const ms = Number(output.match(/^TotalTime: (\d+)\s*$/m)?.[1]);

	assert(Number.isFinite(ms) && ms > 0);
	assert.match(shell("pidof", app), /^\d+/);

	if (i === 0) {
		firstMs = ms;
	} else {
		samples.push(ms);
	}
}

samples.sort((a, b) => a - b);
await delay(5000);
const report = shell("dumpsys", "meminfo", app);
const pssKiB = Number(report.match(/TOTAL PSS:\s+(\d+)/)?.[1]);
const rssKiB = Number(report.match(/TOTAL RSS:\s+(\d+)/)?.[1]);
assert(pssKiB > 0 && rssKiB > 0);
console.log(JSON.stringify({
	name: "android-cold", mode, repeat, firstMs, unit: "ms",
	mean: samples.reduce((sum, item) => sum + item, 0) / repeat,
	median: (samples[Math.floor((repeat - 1) / 2)] + samples[Math.floor(repeat / 2)]) / 2,
	p95: samples[Math.ceil(repeat * 0.95) - 1], peakMs: samples.at(-1), pssKiB, rssKiB,
}));
