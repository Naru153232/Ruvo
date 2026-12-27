/**
 * 生体認証の SDK を代役で検証する。OS の確認画面は開かない。
 * 実行例: node --experimental-strip-types scripts/verify-biometrics.ts
 */
import assert from "node:assert/strict";
import { createBiometricMock } from "../packages/ruvo/src/device/biometric-mock.ts";

const reason = "メモを開くために確認します";
const allowed = createBiometricMock("success");

await allowed.authenticate(reason);
await assert.rejects(allowed.authenticate(" "), { code: "invalid" });
await assert.rejects(allowed.authenticate("あ".repeat(86)), { code: "too_large" });

for (const code of ["denied", "cancelled", "unavailable"] as const) {
	const refused = createBiometricMock(code);

	assert.equal(refused.isAvailable(), code !== "unavailable");
	await assert.rejects(refused.authenticate(reason), { code });
}

console.log("生体認証の SDK を検証しました");
