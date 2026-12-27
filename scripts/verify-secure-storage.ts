/**
 * 機密情報の保存の SDK を代役で検証する。値は架空で、OS の保管場所には触れない。
 * 実行例: node --experimental-strip-types scripts/verify-secure-storage.ts
 */
import assert from "node:assert/strict";
import { createSecretMock } from "../packages/ruvo/src/data/secret-mock.ts";

/** 保存、差し替え、削除を順に確かめる。 */
async function keep(): Promise<void> {
	const secrets = createSecretMock();

	assert.equal(await secrets.get("session"), null);
	await secrets.set("session", "架空の値");
	await secrets.set("session", "次の架空の値");
	assert.equal(await secrets.get("session"), "次の架空の値");
	await secrets.remove("session");
	await secrets.remove("session");
	assert.equal(await secrets.get("session"), null);
}

/** 大きすぎる値と、使えない環境での失敗を確かめる。 */
async function fail(): Promise<void> {
	const large = "x".repeat(8 * 1024 + 1);

	await assert.rejects(createSecretMock().set("session", large), { code: "too_large" });
	assert.equal(createSecretMock("unavailable").isAvailable(), false);
	await assert.rejects(createSecretMock("denied").get("session"), { code: "denied" });
}

await keep();
await fail();
console.log("機密情報の保存の SDK を検証しました");
