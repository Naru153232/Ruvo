// ruvo/system が、ネイティブのホストとブラウザのそれぞれに正しく渡すことを検証する。
import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

installMockHost();
const engine = (globalThis as any).__ruvo;
const { System } = await import("ruvo/system");

test("invalid URLs and brightness are rejected before reaching the host", async () => {
	await assert.rejects(System.openURL("javascript:alert(1)"), { code: "invalid" });
	await assert.rejects(System.openURL("file:///etc/passwd"), { code: "invalid" });
	await assert.rejects(System.setBrightness(Number.NaN), { code: "invalid" });
});

test("登録したアイコンに切り替え、null のときだけ既定に戻す", async (t) => {
	const { hostInfo, commit } = engine;
	const calls: unknown[][] = [];
	let current: string | null = null;

	t.after(() => Object.assign(engine, { hostInfo, commit }));
	// Android の DeviceEvents は引数を JSONObject で読む。取得でも空のオブジェクトが必要。
	engine.commit = (ops: [string, number, string, string, string, string][]) => {
		for (const [kind, id, command, module, method, text] of ops) {
			const args = JSON.parse(text);

			calls.push([kind, command, module, method, args]);

			if (method === "setAppIcon") {
				current = args.name;
			}

			const value = method === "appIcon" ? { supported: true, name: current } : null;

			engine.deviceResult({ id, value: JSON.stringify(value) });
		}
	};

	for (const name of ["ios", "android"]) {
		engine.hostInfo = { name, native: ["system"] };
		await System.setAppIcon("night_2");
		assert.deepEqual(await System.appIcon(), { supported: true, name: "night_2" });
		await System.setAppIcon(null);
		assert.deepEqual(await System.appIcon(), { supported: true, name: null });
		assert.deepEqual(calls.splice(0), [
			["service", "native", "system", "setAppIcon", { name: "night_2" }],
			["service", "native", "system", "appIcon", {}],
			["service", "native", "system", "setAppIcon", { name: null }],
			["service", "native", "system", "appIcon", {}],
		]);
	}
});

test("アイコン名の誤りをホストに渡さず、非対応でも現在値を取得できる", async (t) => {
	const { hostInfo, commit } = engine;

	t.after(() => Object.assign(engine, { hostInfo, commit }));
	engine.hostInfo = { name: "ios", native: ["system"] };
	engine.commit = t.mock.fn(() => {
		throw new Error("アイコンの変更を依頼してはいけません");
	});

	for (const value of [undefined, 1, {}, "", "Night", "1a", "a-b", "a".repeat(41)]) {
		await assert.rejects(System.setAppIcon(value as string), { code: "invalid" });
	}

	for (const name of ["web", "macos", "windows", "linux", "android", "ios"]) {
		engine.hostInfo = { name, native: [] };
		assert.deepEqual(await System.appIcon(), { supported: false, name: null });
		await assert.rejects(System.setAppIcon(null), { code: "unavailable" });
	}

	assert.equal(engine.commit.mock.callCount(), 0);
});

test("web reports connectivity and marks missing features unavailable", async () => {
	engine.hostInfo = { ...engine.hostInfo, name: "web" };
	const states: boolean[] = [];
	const stop = System.onConnectivityChange((value) => states.push(value.connected));

	assert.equal(System.isAvailable(), true);

	if ((globalThis as any).navigator?.onLine !== undefined) {
		assert.equal((await System.connectivity()).connected, true);
		assert.deepEqual(states, [true]);
	} else {
		await assert.rejects(System.connectivity(), { code: "unavailable" });
	}

	await assert.rejects(System.app(), { code: "unavailable" });
	await assert.rejects(System.brightness(), { code: "unavailable" });
	await assert.rejects(System.openSettings(), { code: "unavailable" });
	assert.equal(typeof (await System.device()).timeZone, "string");
	stop();
});
