/**
 * 連絡先 (ruvo/contacts) の SDK を代役のホストで検証する。OS の連絡先には触れない。
 * 実行例: node --experimental-strip-types scripts/verify-contacts.ts
 */
import assert from "node:assert/strict";
import { installNativeHost } from "./lib/native-host.ts";
import { Contacts } from "../packages/ruvo/src/device/contacts.ts";

const sample = { id: "c1", givenName: "花子", familyName: "山田", phones: [{ label: "携帯", value: "090-0000-0000" }] };
const host = installNativeHost(["contacts"], (call) => {
	switch (call.method) {
		case "status":
			return "authorized";
		case "query":
			return [sample];
		case "create":
			return { id: "c2" };
		case "pick":
			return sample;
		default:
			return { error: "invalid" };
	}
});

assert.equal(Contacts.isAvailable(), true);
assert.equal(await Contacts.status(), "authorized");
assert.deepEqual(await Contacts.query({ search: "山田", limit: 5 }), [sample]);
assert.deepEqual(host.calls.at(-1), { module: "contacts", method: "query", args: { search: "山田", limit: 5 } });
assert.deepEqual(await Contacts.create({ givenName: "太郎", phones: ["000"] }), { id: "c2" });

// 選択画面は押下の中でだけ開ける。
await assert.rejects(Contacts.pick(), { code: "denied" });
host.press();
assert.deepEqual(await Contacts.pick(), sample);

installNativeHost([], () => null);
assert.equal(Contacts.isAvailable(), false);
await assert.rejects(Contacts.status(), { code: "unavailable" });

console.log("連絡先の SDK を検証しました");
