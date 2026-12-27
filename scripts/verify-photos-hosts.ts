/**
 * 写真 (ruvo/photos) の iOS 以外の経路を検証する。
 * 実行例: node --experimental-strip-types scripts/verify-photos-hosts.ts
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { runtime } from "../packages/ruvo/src/core/runtime.ts";
import { Photos } from "../packages/ruvo/src/device/photos.ts";

// Web の保存は、中身から拡張子を決めてダウンロードする。
const links: { download: string; href: string }[] = [];

Object.assign(globalThis, {
	__ruvo: { hostInfo: { name: "web" }, onEvent() {}, commit() {} },
	document: {
		createElement: () => {
			const link = { download: "", href: "", click() {} };

			links.push(link);
			return link;
		},
	},
});
runtime.gesture = {};
assert.equal(await Photos.status(), "authorized");
assert.deepEqual(await Photos.save("iVBORw0KGgo="), { id: null });
assert.match(links.at(-1)!.download, /^ruvo-\d+\.png$/);
await assert.rejects(Photos.save("AAAA"), { code: "invalid" });

// Windows と Linux の処理は、Rust の単体テストで確かめる。
execFileSync("cargo", ["test", "-p", "ruvo-desktop", "--features", "photos", "photos"], { stdio: "inherit" });

console.log("写真の各 OS の経路を検証しました");
