/**
 * 通信の SDK を代役で検証する。外部には接続しない。
 * 実行例: node --experimental-strip-types scripts/verify-network.ts
 */
import assert from "node:assert/strict";
import { createNetworkMock } from "../packages/ruvo/src/data/network-mock.ts";

const url = "https://example.com/greeting";

/** 渡した内容と、応答の読み方を確かめる。 */
async function exchange(): Promise<void> {
	const network = createNetworkMock(({ method, body }) => {
		assert.equal(method, "POST");
		assert.equal(body, "こんにちは");
		return { status: 404, headers: { "x-kind": "sample" }, body: '{"found":false}' };
	});
	const answer = await network.request(url, { method: "POST", body: "こんにちは" });

	assert.equal(answer.ok, false);
	assert.equal(answer.headers["x-kind"], "sample");
	assert.deepEqual(answer.json(), { found: false });
}

/** 危険な宛先とヘッダー、本文を持てない方法を、送る前に断る。 */
async function reject(): Promise<void> {
	const network = createNetworkMock(() => assert.fail("検査を通ってはいけない"));

	for (const address of ["http://example.com/", "https://user@example.com/", "https://"]) {
		await assert.rejects(network.request(address), { code: "invalid" });
	}

	await assert.rejects(network.request(url, { headers: { cookie: "a=b" } }), { code: "invalid" });
	await assert.rejects(network.request(url, { body: "本文" }), { code: "invalid" });
}

/** 相手の失敗と中止を区別する。 */
async function fail(): Promise<void> {
	await assert.rejects(createNetworkMock(() => "timeout").request(url), { code: "timeout" });

	const request = createNetworkMock(() => ({})).request(url);

	request.cancel();
	await assert.rejects(request, { code: "cancelled" });
}

await exchange();
await reject();
await fail();
console.log("通信の SDK を検証しました");
