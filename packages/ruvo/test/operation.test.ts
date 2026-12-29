// 端末への依頼を始める前、最中と完了後で、それぞれの中止処理を確認する。
import assert from "node:assert/strict";
import { test } from "node:test";
import { installMockHost } from "./mock-host.ts";

installMockHost();
const { DeviceError, task, whenSettled } = await import("ruvo/operation");

test("中止と完了が重なっても後始末は一度だけで、遅い応答は取り込まない", async () => {
	let releases = 0;
	let stops = 0;
	let finish: () => void;
	const job = whenSettled(task<void>((done) => {
		finish = done;
		return () => { stops++; };
	}), () => { releases++; });

	await Promise.resolve();
	job.cancel();
	assert.equal(releases, 1);
	finish!();
	job.cancel();
	await assert.rejects(job, { code: "cancelled" });
	assert.equal(stops, 1);
	assert.equal(releases, 1);
});

test("開始前の中止では処理を呼ばず、開始中の中止では戻り値の停止処理を一度呼ぶ", async () => {
	let starts = 0;
	let stops = 0;
	const early = task<void>(() => { starts++; });

	early.cancel();
	await assert.rejects(early, { code: "cancelled" });
	assert.equal(starts, 0);

	const during = task<void>((done) => {
		starts++;
		during.cancel();
		done();
		return () => { stops++; };
	});

	await assert.rejects(during, { code: "cancelled" });
	during.cancel();
	assert.equal(starts, 1);
	assert.equal(stops, 1);
});

test("開始中に成功や失敗で完了した場合は停止処理を呼ばない", async () => {
	let stops = 0;
	const success = task<number>((done) => {
		done(1);
		success.cancel();
		return () => { stops++; };
	});
	const failure = task<void>((_, fail) => {
		fail(new DeviceError("io"));
		failure.cancel();
		return () => { stops++; };
	});

	assert.equal(await success, 1);
	await assert.rejects(failure, { code: "io" });
	assert.equal(stops, 0);
});
