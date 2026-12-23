// 架空の位置と時刻で、ブラウザの応答・拒否・遅延・中止を検査する。
import assert from "node:assert/strict";
import { test, type TestContext } from "node:test";
import type { Engine } from "velix/runtime";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as unknown as { __velix: Engine }).__velix;
const cleanup: (() => void)[] = [];
engine.hostInfo = { name: "web", storage: false };
engine.onDispose = (fn) => { cleanup.push(fn); };
const { render } = await import("velix");
const { jsx } = await import("velix/jsx-runtime");
const { Location } = await import("velix/device");
const { createLocationMock } = await import("velix/location-mock");

const fix = { latitude: 12.346, longitude: -45.676, accuracy: 20.1, timestamp: 1234567 };
const expected = { latitude: 12.35, longitude: -45.68, accuracy: 821, timestamp: 1234567 };

/** ボタンを通して一回だけ利用者の押下を発生させる。 */
function press<T>(action: () => T): T {
	let result!: T;

	/** 押下が返した Promise をそのまま呼び出し元に渡す。 */
	function run(): void { result = action(); }
	render(jsx("button", { onPress: run, children: "位置を確認" }));
	host.emit(host.root!.id, "click");
	return result;
}

/** 代役を設置する前の定義を各試験の最後に復元する。 */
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

/** この試験専用の位置取得、停止と許可状態を記録する。 */
function browser(t: TestContext) {
	engine.hostInfo = { name: "web", storage: false };
	const watches: { success: (result: unknown) => void; error: (error: unknown) => void }[] = [];
	const stopped: number[] = [];
	const activation = { isActive: true };
	const fixture = { coords: { ...fix, altitude: 87, speed: 34 }, timestamp: fix.timestamp };
	const api = {
		/** 先頭の番号 0 も有効な識別子として扱う。 */
		watchPosition(success: (r: unknown) => void, error: (e: unknown) => void, options: unknown) {
			assert.deepEqual(options, { enableHighAccuracy: false, maximumAge: 0, timeout: 15_000 });
			watches.push({ success, error });
			return watches.length - 1;
		},
		/** 二重解除を検出できるよう順に記録する。 */
		clearWatch(id: number) { stopped.push(id); },
	};
	const permissions = {
		/** 照会しても実際の測位を開始しない。 */
		async query(item: unknown) {
			assert.deepEqual(item, { name: "geolocation" });
			return { state: "prompt" };
		},
	};

	replace(t, "isSecureContext", true);
	replace(t, "navigator", { geolocation: api, userActivation: activation, permissions });
	return { watches, stopped, fixture, api, activation, permissions };
}

test("状態照会、非対応、利用者の操作がない呼び出しは測位しない", async (t) => {
	const { watches, activation, permissions } = browser(t);

	assert(Location.isAvailable());
	assert.equal(await Location.permission(), "prompt");
	permissions.query = async () => { throw new Error("未対応"); };
	assert.equal(await Location.permission(), "unknown");
	permissions.query = async () => ({ state: "不正" });
	await assert.rejects(Location.permission(), { code: "io" });
	await assert.rejects(Location.current(), { code: "denied" });
	activation.isActive = false;
	await assert.rejects(press(Location.current), { code: "denied" });
	replace(t, "isSecureContext", false);
	assert.equal(Location.isAvailable(), false);
	await assert.rejects(press(Location.current), { code: "unavailable" });
	assert.equal(watches.length, 0);
});

test("一件で解除して座標を丸め、精度と時刻以外の詳細をアプリへ渡さない", async (t) => {
	const { watches, stopped, fixture } = browser(t);
	const result = press(Location.current);

	await assert.rejects(press(Location.current), { code: "busy" });
	assert.equal(watches.length, 1);
	watches[0].success(fixture);
	watches[0].error({ code: 1 });
	const value = await result;

	assert.deepEqual(value, expected);
	assert(Object.isFrozen(value));
	result.cancel();
	assert.deepEqual(stopped, [0]);
});

test("拒否と位置不明、時間切れ、不正な応答を区別し、毎回監視を終了する", async (t) => {
	const { watches, stopped } = browser(t);

	for (const [code, reason] of [[1, "denied"], [2, "unavailable"], [3, "timeout"], [0, "io"]]) {
		const result = press(Location.current);

		await Promise.resolve();
		watches.at(-1)!.error({ code, message: "端末情報" });
		await assert.rejects(result, { code: reason });
	}

	for (const data of [null, {}, { ...fix, latitude: 90.1 }, { ...fix, accuracy: -1 }]) {
		const result = press(Location.current);

		await Promise.resolve();
		watches.at(-1)!.success({ coords: data, timestamp: fix.timestamp });
		await assert.rejects(result, { code: "io" });
	}

	assert.deepEqual(stopped, [0, 1, 2, 3, 4, 5, 6, 7]);
});

test("中止と背面移行では遅れて届いた座標を読み取らず、新しい依頼に混ぜない", async (t) => {
	const { watches, stopped, fixture } = browser(t);
	const before = press(Location.current);

	before.cancel();
	await assert.rejects(before, { code: "cancelled" });
	assert.equal(watches.length, 0);
	const first = press(Location.current);

	await Promise.resolve();
	first.cancel();
	await assert.rejects(first, { code: "cancelled" });
	const next = press(Location.current);

	await Promise.resolve();
	let read = false;

	watches[0].success(Object.defineProperty({}, "coords", { get: () => { read = true; } }));
	host.emit(0, "pause");
	await assert.rejects(next, { code: "cancelled" });
	await assert.rejects(press(Location.current), { code: "denied" });
	host.emit(0, "resume");
	const last = press(Location.current);

	await Promise.resolve();
	watches[2].success(fixture);
	assert.deepEqual(await last, expected);
	assert.equal(read, false);
	assert.deepEqual(stopped, [0, 1, 2]);
});

test("許可画面に応答がなくても時間切れで解除し、遅い応答を無視する", async (t) => {
	const { watches, stopped, fixture } = browser(t);
	let fire!: () => void;

	replace(t, "setTimeout", (callback: () => void, limit: number) => {
		assert.equal(limit, 30_000);
		fire = callback;
		return 43;
	});
	replace(t, "clearTimeout", (id: number) => assert.equal(id, 43));
	const request = press(Location.current);

	await Promise.resolve();
	fire();
	watches[0].success(fixture);
	await assert.rejects(request, { code: "timeout" });
	assert.deepEqual(stopped, [0]);
});

test("同期完了でも取得番号の返却後に解除する", async (t) => {
	const { stopped, fixture, api } = browser(t);

	api.watchPosition = (success) => { success(fixture); return 74; };
	assert.deepEqual(await press(Location.current), expected);
	assert.deepEqual(stopped, [74]);
});

test("代役も値の検査と中止を実行し、位置を要求しない", async (t) => {
	const { watches } = browser(t);
	const mock = createLocationMock(fix);

	assert.deepEqual(await mock.current(), expected);
	assert.equal(await mock.permission(), "granted");
	assert.equal(await createLocationMock("denied").permission(), "denied");
	assert(!createLocationMock("unavailable").isAvailable());
	await assert.rejects(createLocationMock("denied").current(), { code: "denied" });

	for (const value of [
		{ longitude: -181 }, { latitude: NaN }, { accuracy: Infinity }, { timestamp: -1 },
		{ timestamp: 9e15 }, { timestamp: 100.5 }, { latitude: "1" as unknown as number },
	]) {
		await assert.rejects(createLocationMock({ ...fix, ...value }).current(), { code: "invalid" });
	}

	const request = mock.current();

	request.cancel();
	await assert.rejects(request, { code: "cancelled" });
	assert.equal(watches.length, 0);
});

test("ネイティブの不正な応答を表示せず、取消番号と次の位置を区別する", async (t) => {
	const original = engine.commit;
	const ops: unknown[][] = [];

	engine.hostInfo = { name: "android", location: true, storage: false };
	engine.commit = (batch) => {
		if (batch[0][0] === "location") {
			ops.push(...batch);
		} else {
			original(batch);
		}
	};
	t.after(() => {
		engine.commit = original;
		engine.hostInfo = { name: "web", storage: false };
	});
	const check = Location.permission();

	await Promise.resolve();
	engine.deviceResult!({ id: engine.deviceId!, value: "unexpected" });
	await assert.rejects(check, { code: "io" });

	for (const value of [null, "{}", "{", JSON.stringify({ ...fix, longitude: 200 }), " ".repeat(513)]) {
		const request = press(Location.current);

		await Promise.resolve();
		engine.deviceResult!({ id: engine.deviceId!, value });
		await assert.rejects(request, { code: "io" });
	}

	const cancelled = press(Location.current);

	await Promise.resolve();
	const id = engine.deviceId!;

	cancelled.cancel();
	await assert.rejects(cancelled, { code: "cancelled" });
	assert.deepEqual(ops.at(-1), ["location", id, "cancel"]);
	const valid = press(Location.current);

	await Promise.resolve();
	engine.deviceResult!({ id, value: null, error: "denied" });
	engine.deviceResult!({ id: engine.deviceId!, value: JSON.stringify(fix) });
	assert.deepEqual(await valid, expected);
});

test("差し替え時に許可照会と位置の待機を両方中止する", async (t) => {
	const { stopped, permissions } = browser(t);

	permissions.query = () => new Promise(() => {});
	const request = press(Location.current);
	const permission = Location.permission();

	await assert.rejects(Location.permission(), { code: "busy" });

	for (const release of cleanup) {
		release();
	}

	await assert.rejects(request, { code: "cancelled" });
	await assert.rejects(permission, { code: "cancelled" });
	assert.deepEqual(stopped, [0]);
});
