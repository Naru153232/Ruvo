// ruvo/mac-os が、macOS のホストにだけ依頼を渡し、続けて届く値を種類ごとに分けることを検証する。
import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

installMockHost();
const engine = (globalThis as any).__ruvo;
const { MacOS } = await import("ruvo/mac-os");

test("other systems report the features as unavailable", async () => {
	engine.hostInfo = { ...engine.hostInfo, native: ["windows"] };

	assert.equal(MacOS.isAvailable(), false);
	await assert.rejects(MacOS.setBadge("1"), { code: "unavailable" });
});

test("removing the toolbar sends an empty list", async () => {
	const sent: any[] = [];
	const commit = engine.commit;

	engine.hostInfo = { ...engine.hostInfo, native: ["mac"] };
	engine.commit = (list: any[]) => {
		sent.push(...list);
		// ホストの返事の代わり。中止の知らせには答えない。
		engine.deviceResult({ id: sent[0][1], value: "null" });
	};

	try {
		await MacOS.setToolbar(null);
	} finally {
		engine.commit = commit;
	}

	assert.deepEqual(sent[0].slice(2), ["native", "mac", "setToolbar", '{"items":[]}']);
});
