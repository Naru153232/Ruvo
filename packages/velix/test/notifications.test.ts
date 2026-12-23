// 実際の OS に通知せず、呼び出し時の操作条件、非同期の応答と入力制限を確かめる。
import { test, type TestContext } from "node:test";
import assert from "node:assert/strict";
import type { Engine } from "velix/runtime";
import type { NotificationMessage, PermissionName } from "velix/notifications";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as unknown as { __velix: Engine }).__velix;
const { render } = await import("velix");
const { jsx } = await import("velix/jsx-runtime");
const { Notifications, Permissions } = await import("velix/notifications");
const { createNotificationMock } = await import("velix/notification-mock");
const sample = { title: "休憩", body: "少し目を休めましょう。" };

/** 実際にボタンのイベントが届いている間だけ処理を実行する。 */
function press<T>(handle: () => T): T {
	let result!: T;

	/** 押したときに返された Promise をアプリと同様に保持する。 */
	function run(): void { result = handle(); }
	render(jsx("button", { onPress: run, children: "通知" }));
	host.emit(host.root!.id, "click");
	return result;
}

/** ブラウザのプロパティをテスト終了時に元どおりにする。 */
function replace(t: TestContext, key: string, value: unknown): void {
	const previous = Object.getOwnPropertyDescriptor(globalThis, key);

	Object.defineProperty(globalThis, key, { configurable: true, value });
	t.after(() => {
		if (previous) {
			Object.defineProperty(globalThis, key, previous);
		} else {
			Reflect.deleteProperty(globalThis, key);
		}
	});
}

/** ブラウザの API の代役で、確認と投稿の回数を別々に調べる。 */
function browser(t: TestContext) {
	engine.hostInfo = { name: "web", storage: false };
	const userActivation = { isActive: true };

	class Notice {
		static permission = "default";
		static answer = "granted";
		static prompts = 0;
		static messages: unknown[] = [];

		/** 利用者が選んだ状態を返す。 */
		static async requestPermission(): Promise<string> {
			this.prompts++;
			this.permission = this.answer;
			return this.answer;
		}

		/** テスト中に OS の通知を出さず要求を記録する。 */
		constructor(title: string, options: object) {
			Notice.messages.push({ title, ...options });
		}
	}
	replace(t, "isSecureContext", true);
	replace(t, "Notification", Notice);
	replace(t, "navigator", { userActivation });
	return { Notice, userActivation };
}

test("照会だけでは許可画面を表示せず、未許可での投稿も確認を開始しない", async (t) => {
	const { Notice } = browser(t);

	assert.equal(Permissions.isAvailable("notifications"), true);
	assert.equal(Notifications.isAvailable(), true);
	assert.equal(await Permissions.query("notifications"), "prompt");
	await assert.rejects(press(() => Notifications.show(sample)), { code: "denied" });
	await assert.rejects(Permissions.request("notifications"), { code: "denied" });
	assert.equal(Notice.prompts, 0);
	assert.equal(await press(() => Permissions.request("notifications")), "granted");
	assert.equal(Notice.prompts, 1);
	await press(() => Notifications.show(sample));
	assert.deepEqual(Notice.messages, [{ ...sample, silent: true, tag: "velix.local" }]);
});

test("拒否と保留を区別し、拒否後は自動で許可を再要求しない", async (t) => {
	const { Notice } = browser(t);

	Notice.answer = "default";
	assert.equal(await press(() => Permissions.request("notifications")), "prompt");
	Notice.answer = "denied";
	assert.equal(await press(() => Permissions.request("notifications")), "denied");
	assert.equal(await press(() => Permissions.request("notifications")), "denied");
	assert.equal(Notice.prompts, 2);
	await assert.rejects(press(() => Notifications.show(sample)), { code: "denied" });
	assert.deepEqual(Notice.messages, []);
});

test("同じボタンでの二重投稿、遅延投稿、ブラウザの操作失効を拒む", async (t) => {
	const { Notice, userActivation } = browser(t);

	Notice.permission = "granted";
	const [first, second] = press(() => [Notifications.show(sample), Notifications.show(sample)]);

	await first;
	await assert.rejects(second, { code: "denied" });
	await assert.rejects(press(() => Promise.resolve().then(() => Notifications.show(sample))),
		{ code: "denied" });
	userActivation.isActive = false;
	await assert.rejects(press(() => Notifications.show(sample)), { code: "denied" });
	assert.equal(Notice.messages.length, 1);
});

test("安全な接続がない場合や非対応のホストでは端末を操作しない", async (t) => {
	browser(t);
	replace(t, "isSecureContext", false);
	assert.equal(Notifications.isAvailable(), false);
	await assert.rejects(Permissions.query("notifications"), { code: "unavailable" });
	engine.hostInfo = { name: "headless", storage: false };
	await assert.rejects(press(() => Notifications.show(sample)), { code: "unavailable" });
	const name = "other" as PermissionName;

	assert.equal(Permissions.isAvailable(name), false);
	await assert.rejects(Permissions.query(name), { code: "invalid" });
});

test("制御文字とバイト上限を検査し、直後の中止では何も投稿しない", async (t) => {
	const { Notice } = browser(t);

	Notice.permission = "granted";

	for (const m of [null, [], {}, { title: 1 }, { ...sample, body: null },
		...["", "　", "a\nb", "c\0", "\ud800", "x\u2029"].map((title) => ({ title }))]) {
		await assert.rejects(press(() => Notifications.show(m as NotificationMessage)), { code: "invalid" });
	}

	await assert.rejects(press(() => Notifications.show({ title: "🌸".repeat(65) })), { code: "too_large" });
	await assert.rejects(press(() => Notifications.show({ ...sample, body: "x".repeat(1025) })),
		{ code: "too_large" });
	const task = press(() => Notifications.show(sample));

	task.cancel();
	await assert.rejects(task, { code: "cancelled" });
	assert.equal(Notice.messages.length, 0);
	await press(() => Notifications.show({ title: "🌸".repeat(64), body: "x".repeat(1024) }));
	assert.equal(Notice.messages.length, 1);
});

test("端末での中止後の応答と未知の権限状態をほかの要求に渡さない", async (t) => {
	const original = engine.commit;
	const ops: unknown[][] = [];

	engine.hostInfo = { name: "android", storage: false, notifications: true };
	engine.commit = (batch) => {
		if (batch[0][0] === "notification") {
			ops.push(...batch);
		} else {
			original(batch);
		}
	};
	t.after(() => { engine.commit = original; });
	const first = press(() => Permissions.request("notifications"));

	await Promise.resolve();
	const id = engine.deviceId!;

	assert.deepEqual(ops, [["notification", id, "request"]]);
	first.cancel();
	await assert.rejects(first, { code: "cancelled" });
	assert.deepEqual(ops[1], ["notification", id, "cancel"]);
	const next = Permissions.query("notifications");

	await Promise.resolve();
	engine.deviceResult!({ id, value: "granted" });
	engine.deviceResult!({ id: engine.deviceId!, value: "unknown" });
	await assert.rejects(next, { code: "io" });
	const posted = press(() => Notifications.show(sample));

	await Promise.resolve();
	assert.deepEqual(ops.at(-1), ["notification", engine.deviceId, "show", sample.title, sample.body]);
	engine.deviceResult!({ id: engine.deviceId!, value: null });
	await posted;
});

test("代役の許可と記録はインスタンスごとに分離される", async () => {
	const a = createNotificationMock("granted");
	const b = createNotificationMock("denied");

	assert.equal(await a.permissions.query("notifications"), "prompt");
	assert.equal(await a.permissions.request("notifications"), "granted");
	assert.equal(await b.permissions.request("notifications"), "denied");
	await a.notifications.show(sample);
	await assert.rejects(b.notifications.show(sample), { code: "denied" });
	assert.deepEqual(a.posted, [sample]);
	assert.deepEqual(b.posted, []);
});
