/**
 * 写真 (ruvo/photos) の SDK を代役のホストで検証する。
 * 実行例: node --experimental-strip-types scripts/verify-photos.ts
 */
import assert from "node:assert/strict";
import { installNativeHost } from "./lib/native-host.ts";
import { Photos } from "../packages/ruvo/src/device/photos.ts";

const picked = [{ name: "a", type: "image/jpeg", originalWidth: 10, originalHeight: 10, data: "AAAA" }];
const host = installNativeHost(["photos"], (call) => {
	switch (call.method) {
		case "save":
			return { id: "p1" };
		case "pick":
			return picked;
		default:
			return "authorized";
	}
});

assert.equal(await Photos.status("addOnly"), "authorized");
assert.deepEqual(host.calls.at(-1)!.args, { access: "addOnly" });
assert.deepEqual(await Photos.save("iVBORw0KGgo="), { id: "p1" });
await assert.rejects(Photos.pick(), { code: "denied" });
host.press();
assert.deepEqual(await Photos.pick({ limit: 3 }), picked);
assert.equal(host.calls.at(-1)!.args.limit, 3);

console.log("写真の SDK を検証しました");
