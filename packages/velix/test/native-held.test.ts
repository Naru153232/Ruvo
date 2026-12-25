// 起動直後に届く購入とトークンを、受け取り口ができてから渡すよう、ネイティブ側へ知らせることを検査する。
import assert from "node:assert/strict";
import { test } from "node:test";

type Call = { module: string; method: string; args: unknown };

const calls: Call[] = [];
const engine: any = {
	hostInfo: { name: "ios", storage: false, native: ["purchases", "liveActivities"] },
	onEvent() {},
	/** ネイティブへの依頼だけを記録し、古いホストと同じ失敗を返す。 */
	commit(ops: unknown[][]) {
		for (const op of ops) {
			if (op[0] === "service" && op[2] === "native") {
				const [, id, , module, method, args] = op as [string, number, string, string, string, string];

				calls.push({ module, method, args: JSON.parse(args) });
				queueMicrotask(() => {
					engine.deviceResult?.({ id, value: null, error: "invalid" });
				});
			}
		}
	},
};

(globalThis as any).__velix = engine;

const { runtime } = await import("velix/runtime");
const { Purchases } = await import("velix/purchases");
const { LiveActivities } = await import("velix/live-activities");

/** ホストと同じ形で、続けて届く値を送る。 */
function emit(module: string, name: string, data: unknown): void {
	for (const listener of [...(runtime.listeners.get("native") ?? [])]) {
		listener({ module, name, data } as never);
	}
}

/** 予約された依頼が送られ、返事が届くのを待つ。 */
function settle(): Promise<void> {
	return new Promise((done) => { setTimeout(done, 5); });
}

test("購入の受け取り口を登録してから、持っている取引を求める", async () => {
	const seen: string[] = [];
	const stop = Purchases.onTransaction((transaction) => { seen.push(transaction.id); });

	// 知らせが失敗しても、処理されない Promise の失敗にしない。
	await settle();
	assert.deepEqual(calls.splice(0), [
		{ module: "purchases", method: "listen", args: { name: "transaction" } },
	]);
	emit("purchases", "transaction", { id: "1", purchaseDate: 0 });
	stop();
	emit("purchases", "transaction", { id: "2", purchaseDate: 0 });
	assert.deepEqual(seen, ["1"]);
});

test("ライブアクティビティのイベントは、種類ごとに求める", async () => {
	LiveActivities.onStateChange(() => {})();
	LiveActivities.onPushToken(() => {})();
	LiveActivities.onPushToStartToken(() => {})();
	await settle();
	assert.deepEqual(calls.splice(0).map((call) => call.args), [
		{ name: "state" }, { name: "pushToken" }, { name: "pushToStartToken" },
	]);
});

test("使えない端末では何も送らない", async () => {
	engine.hostInfo.native = [];
	Purchases.onTransaction(() => {})();
	await settle();
	assert.deepEqual(calls, []);
});
