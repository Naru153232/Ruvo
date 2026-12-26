// 写真の保存だけは、ほかのネイティブ呼び出しより大きな引数を送れることを検査する。
import assert from "node:assert/strict";
import { test } from "node:test";

const sent: string[] = [];
const engine: any = {
	hostInfo: { name: "ios", storage: false, native: ["photos", "contacts"] },
	onEvent() {},
	/** 保存できたものとして返す。 */
	commit(ops: unknown[][]) {
		for (const [, id, , , , args] of ops as [string, number, string, string, string, string][]) {
			sent.push(args);
			queueMicrotask(() => {
				engine.deviceResult?.({ id, value: '{"id":"1"}' });
			});
		}
	},
};

(globalThis as any).__ruvo = engine;

const { callNative } = await import("ruvo/native");
const { Photos } = await import("ruvo/photos");

/** 指定した大きさの中身を base64 にする。 */
function base64(bytes: number): string {
	return "A".repeat(Math.ceil(bytes / 3) * 4);
}

test("8 MiB までの写真を保存し、超えたら断る", async () => {
	const data = base64(8 * 1024 * 1024);

	assert.deepEqual(await Photos.save(data, { kind: "video", extension: "mp4" }), { id: "1" });
	assert.equal(JSON.parse(sent[0]!).data.length, data.length);
	await assert.rejects(Photos.save(base64(9 * 1024 * 1024)), { code: "too_large" });
	assert.equal(sent.length, 1);
});

test("ほかの呼び出しの上限は 64 KiB のまま", async () => {
	await assert.rejects(callNative("contacts", "search", { data: base64(64 * 1024) }), { code: "too_large" });
	await assert.rejects(callNative("photos", "status", { data: base64(64 * 1024) }), { code: "too_large" });
});
