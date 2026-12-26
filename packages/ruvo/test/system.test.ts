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
