/**
 * macOS の release 版で 1 万行の生成と破棄を 100 回繰り返したときの RSS 増加を検査する。
 * target/release/examples/perf remount plain 100 | node scripts/verify-remount.ts
 */
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";

const lines = readFileSync(0, "utf8").trim().split("\n");
const samples = [1, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100];
const sizes: number[] = [];

assert.equal(lines.length, samples.length, "100 回分の観測点が必要です");

for (const [index, line] of lines.entries()) {
	const sample: unknown = JSON.parse(line);

	assert(sample && typeof sample === "object" && "at" in sample && "list" in sample);
	assert("afterDropKiB" in sample && typeof sample.afterDropKiB === "number");

	const { at, list, afterDropKiB } = sample;

	assert.equal(list, "plain");
	assert.equal(at, samples[index]);
	assert(Number.isSafeInteger(afterDropKiB) && afterDropKiB > 0, "RSS を取得できませんでした");
	sizes.push(afterDropKiB);
}

// OS が途中で回収する場合も検出する。64 MiB はこの試験での再発判定用の余裕。
const growth = Math.max(...sizes) - sizes[0];

console.log(`初回の破棄後からの最大増加量は ${growth} KiB です`);
assert(growth <= 64 * 1024, "破棄後の RSS が初回から 64 MiB を超えて増加しました");
