/**
 * アプリ内課金 (ruvo/purchases) の SDK を代役のホストで検証する。App Store には接続しない。
 * 実行例: node --experimental-strip-types scripts/verify-purchases.ts
 */
import assert from "node:assert/strict";
import { installNativeHost } from "./lib/native-host.ts";
import { Purchases } from "../packages/ruvo/src/device/purchases.ts";

const transaction = {
	id: "1", originalId: "1", productId: "pro", purchaseDate: 1_700_000_000_000, expirationDate: null,
	revocationDate: null, quantity: 1, ownership: "purchased", upgraded: false, appAccountToken: null, jws: "x.y.z",
};
const host = installNativeHost(["purchases"], (call) => {
	switch (call.method) {
		case "products":
			return [{ id: "pro", type: "nonConsumable", displayName: "Pro", description: "", displayPrice: "¥500", price: 500, currency: "JPY", familyShareable: false }];
		case "purchase":
			return { status: "purchased", transaction };
		case "entitlements":
			return [transaction];
		default:
			return true;
	}
});

assert.equal((await Purchases.products(["pro"]))[0].displayPrice, "¥500");
await assert.rejects(Purchases.purchase("pro"), { code: "denied" });
host.press();
const result = await Purchases.purchase("pro");

assert.equal(result.status, "purchased");
assert.ok(result.status === "purchased" && result.transaction.purchaseDate instanceof Date);
assert.equal((await Purchases.entitlements())[0].productId, "pro");
assert.equal(await Purchases.finish("1"), true);

const seen: string[] = [];

Purchases.onTransaction((item) => seen.push(item.id));
host.emit("purchases", "transaction", { ...transaction, id: "2" });
assert.deepEqual(seen, ["2"]);

console.log("アプリ内課金の SDK を検証しました");
