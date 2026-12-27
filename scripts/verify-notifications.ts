/**
 * 通知の予約、取り消し、バッジ、押下の受け取りで、SDK がホストに送る内容を確かめる。
 * Engine は SDK のテストと同じ代役を使う。OS への予約と表示は扱わない。
 *
 * 実行: node --experimental-strip-types scripts/verify-notifications.ts
 */
import assert from "node:assert/strict";
import { installMockHost } from "../packages/ruvo/test/mock-host.ts";
import type { Engine } from "../packages/ruvo/src/core/runtime.ts";

const host = installMockHost();
const engine = (globalThis as unknown as { __ruvo: Engine }).__ruvo;
const { render } = await import("../packages/ruvo/src/index.ts");
const { jsx } = await import("../packages/ruvo/src/jsx-runtime.ts");
const { Notifications } = await import("../packages/ruvo/src/device/notifications.ts");
const { createNotificationMock } = await import("../packages/ruvo/src/device/notification-mock.ts");

const ops: unknown[][] = [];
const commit = engine.commit;

engine.hostInfo = { name: "android", storage: false, notifications: true };
engine.commit = (batch) => {
	if (batch[0]?.[0] === "notification") {
		ops.push(...batch);
	} else {
		commit(batch);
	}
};

/** ボタンを押している間に処理を呼ぶ。 */
function press<T>(handle: () => T): T {
	let result!: T;

	render(jsx("button", { onPress: () => { result = handle(); }, children: "通知" }));
	host.emit(host.root!.id, "click");
	return result;
}

/** ホストが依頼を受け付けたことにして、完了を待つ。 */
async function accept(task: Promise<void>): Promise<unknown[]> {
	await Promise.resolve();
	const id = engine.deviceId!;

	engine.deviceResult!({ id, value: null });
	await task;
	return ops.at(-1)!.slice(2);
}

const at = Date.now() + 60_000;

assert.deepEqual(
	await accept(press(() => Notifications.show({ id: "a", title: "題", link: "app://x", badge: 2, at }))),
	["post", { title: "題", body: "", id: "a", link: "app://x", badge: 2, at }],
);
assert.deepEqual(await accept(Notifications.cancel("a")), ["remove", "a"]);
assert.deepEqual(await accept(Notifications.cancelAll()), ["removeAll"]);
assert.deepEqual(await accept(Notifications.setBadge(0)), ["badge", 0]);
await assert.rejects(Notifications.cancel("a b"), { code: "invalid" });
await assert.rejects(Notifications.setBadge(-1), { code: "invalid" });
await assert.rejects(press(() => Notifications.show({ title: "題", at: Date.now() * 2 })), { code: "invalid" });

// 購読の前に届いた押下は、最初の購読で一度だけ受け取る。
const pressed: unknown[] = [];

host.emit(0, "notification", { id: "a", link: null });
const stop = Notifications.onPress((event) => pressed.push(event));

Notifications.onPress(() => undefined)();
assert.deepEqual(pressed, [{ id: "a" }]);
host.emit(0, "notification", { id: null, link: "app://x" });
assert.deepEqual(pressed.at(-1), { link: "app://x" });
stop();

// テスト用の代役。
const mock = createNotificationMock("granted");

await mock.permissions.request("notifications");
await mock.notifications.show({ id: "a", title: "一", badge: 1 });
await mock.notifications.show({ id: "a", title: "二" });
assert.equal(mock.posted.length, 1);
assert.equal(mock.badge, 1);
await mock.notifications.cancel("a");
assert.equal(mock.posted.length, 0);

console.log("通知: ok");
