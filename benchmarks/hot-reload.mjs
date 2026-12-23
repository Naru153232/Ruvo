/**
 * 保存から各ホストによる描画の通知までを計測する。一時ディレクトリにアプリを作る。
 * 引数は CLI のパスと対象名。Web で --no-open の場合は表示したアドレスを手で開く。
 */
import assert from "node:assert/strict";
import { spawn, execFileSync } from "node:child_process";
import { once } from "node:events";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { performance } from "node:perf_hooks";

const cli = resolve(process.argv[2] ?? "target/release/velix");
const platform = process.argv.slice(3).find(arg => !arg.startsWith("--")) ?? "web";
assert(["web", "macos", "ios", "android"].includes(platform));
const warmup = 5;
const repeat = Number(process.env.VELIX_BENCH_COUNT ?? 30);
assert(Number.isSafeInteger(repeat) && repeat >= 2 && repeat <= 10000);
const scratch = mkdtempSync(join(tmpdir(), "velix-measure-"));
const project = join(scratch, "counter");
let server;

/** 受信確認のログを順に処理して、タイムアウトや途中の終了を明示する。 */
async function waitForFrame(lines, rev, timeout) {
	const timer = setTimeout(() => server.kill("SIGTERM"), timeout);
	let send;
	let applied;

	try {
		while (true) {
			const { value, done } = await lines.next();

			if (done) {
				throw new Error("描画確認が届く前にサーバーが終了しました #" + rev);
			}

			if (value.includes("http://127.0.0.1:")) {
				console.error(value);
			}

			if (value.includes("エラー")) {
				throw new Error(value);
			}

			if (value.startsWith("#" + rev + " 送信: ")) {
				send = performance.now();
			}

			if (value.startsWith("#" + rev + " エンジンに反映しました: " + platform)) {
				applied = performance.now();
			}

			if (value === "#" + rev + " 描画確認: " + platform) {
				return { send, applied, frame: performance.now() };
			}
		}
	} finally {
		clearTimeout(timer);
	}
}

/** 送信、適用、描画確認の各段階を同じ回数と集計方法で比べる。 */
function summarize(times) {
	assert.equal(times.length, repeat);
	times.sort((a, b) => a - b);
	return {
		mean: times.reduce((sum, item) => sum + item, 0) / repeat,
		median: (times[Math.floor((repeat - 1) / 2)] + times[Math.floor(repeat / 2)]) / 2,
		p95: times[Math.ceil(repeat * 0.95) - 1],
	};
}

/** 測定対象のソースに必ず差分が出ることを確認し、表示確認後に次の変更を行う。 */
async function measure(name, file, before, after, lines, startRevision) {
	const path = join(project, "src", file);
	const source = readFileSync(path, "utf8");
	const changed = source.replaceAll(before, after);

	assert.notEqual(changed, source);
	const times = [];
	const sends = [];
	const applications = [];

	for (let i = 0; i < repeat + warmup; i++) {
		const start = performance.now();

		writeFileSync(path, i % 2 ? source : changed);
		const end = await waitForFrame(lines, startRevision + i, 15000);

		assert(start <= end.send && end.send <= end.applied && end.applied <= end.frame);

		if (i >= warmup) {
			times.push(end.frame - start);
			sends.push(end.send - start);
			applications.push(end.applied - start);
		}
	}

	console.log(JSON.stringify({
		name, platform, repeat, unit: "ms",
		...summarize(times), saveToSend: summarize(sends), saveToApplied: summarize(applications),
	}));
}

try {
	execFileSync(cli, ["create", project]);
	const options = process.argv.includes("--no-open") ? ["--no-open"] : [];

	server = spawn(cli, ["dev", platform, "--root", project, ...options], {
		// シミュレーターの標準出力は測定結果の JSON に混ぜない。
		stdio: ["ignore", "ignore", "pipe"],
	});
	const lines = createInterface({ input: server.stderr })[Symbol.asyncIterator]();

	await waitForFrame(lines, 1, 180000);
	await measure("save-to-frame-css", "App.css", "#2563eb", "#047857", lines, 2);
	await measure("save-to-frame-tsx", "App.tsx", "My first Velix app", "カウンター", lines, 2 + repeat + warmup);
} finally {
	if (server && server.exitCode === null && server.signalCode === null) {
		const exited = once(server, "exit");

		server.kill("SIGTERM");
		await exited;
	}

	rmSync(scratch, { recursive: true, force: true });
}
