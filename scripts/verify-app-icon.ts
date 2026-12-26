// `icon` の 1 枚から Web の配布版にアイコン一式ができ、切り替え用の指定の誤りが分かることを確かめる。
// 使い方: node --experimental-strip-types scripts/verify-app-icon.ts <ruvo の CLI>
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { deflateSync } from "node:zlib";

const cli = resolve(process.argv[2] ?? "target/release/ruvo");
const work = mkdtempSync(join(tmpdir(), "ruvo-icon-"));
const app = join(work, "app");

/** PNG の塊を作る。 */
function chunk(type: string, data: Buffer): Buffer {
	const body = Buffer.concat([Buffer.from(type), data]);
	let crc = 0xffffffff;

	for (const byte of body) {
		crc ^= byte;

		for (let bit = 0; bit < 8; bit++) {
			crc = (crc >>> 1) ^ (0xedb88320 & -(crc & 1));
		}
	}

	const out = Buffer.alloc(body.length + 8);

	out.writeUInt32BE(data.length, 0);
	body.copy(out, 4);
	out.writeUInt32BE((crc ^ 0xffffffff) >>> 0, body.length + 4);
	return out;
}

/** 一色の RGB の PNG。 */
function png(side: number): Buffer {
	const header = Buffer.alloc(13);

	header.writeUInt32BE(side, 0);
	header.writeUInt32BE(side, 4);
	header.set([8, 2, 0, 0, 0], 8);
	return Buffer.concat([
		Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
		chunk("IHDR", header),
		chunk("IDAT", deflateSync(Buffer.alloc((side * 3 + 1) * side))),
		chunk("IEND", Buffer.alloc(0)),
	]);
}

// 公開済みの版ではなく、この CLI が書いた SDK で型検査する。
const env = { ...process.env, RUVO_NO_INSTALL: "1" };

try {
	assert.equal(spawnSync(cli, ["init", app], { encoding: "utf8", env }).status, 0);
	mkdirSync(join(app, "node_modules"), { recursive: true });
	symlinkSync(resolve(import.meta.dirname, "../packages/ruvo"), join(app, "node_modules/ruvo"), "junction");
	writeFileSync(join(app, "icon.png"), png(1024));
	writeFileSync(join(app, "ruvo.config.ts"), 'export default { name: "アイコン", icon: "icon.png" };\n');
	const result = spawnSync(cli, ["build", "web", "--root", app], { encoding: "utf8", timeout: 900000, env });

	assert.equal(result.status, 0, result.stdout + result.stderr);
	const out = join(app, "dist/web");

	for (const [file, side] of [["favicon.png", 48], ["apple-touch-icon.png", 180], ["icon-192.png", 192], ["icon-512.png", 512]] as const) {
		assert.ok(existsSync(join(out, file)), file);
		assert.equal(readFileSync(join(out, file)).readUInt32BE(16), side);
	}

	const manifest = JSON.parse(readFileSync(join(out, "manifest.webmanifest"), "utf8"));

	assert.equal(manifest.name, "アイコン");
	assert.match(readFileSync(join(out, "index.html"), "utf8"), /rel="manifest"/);
	// 切り替え用のアイコンは、元のアイコンがないと作れない。
	writeFileSync(join(app, "ruvo.config.ts"), 'export default { alternateIcons: { dark: "icon.png" } };\n');
	const without = spawnSync(cli, ["build", "web", "--root", app], { encoding: "utf8", timeout: 900000, env });

	assert.notEqual(without.status, 0);
	assert.match(without.stdout + without.stderr, /alternateIcons needs icon/);
	console.log("アプリのアイコンの確認に成功しました");
} finally {
	rmSync(work, { recursive: true, force: true });
}
