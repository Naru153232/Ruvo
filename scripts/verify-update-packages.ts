/**
 * `ruvo update` が依存をすべて更新し、版が変わったものだけを表示することを、npm の代わりで調べる。
 *
 * `node --experimental-strip-types scripts/verify-update-packages.ts <ruvo の本体>`。
 * macOS と Linux 用。通信はしない。
 */
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join, resolve } from "node:path";

const ruvo = resolve(process.argv[2] ?? "ruvo");
const work = mkdtempSync(join(tmpdir(), "ruvo-update-packages-"));
const app = join(work, "app");
const bin = join(work, "bin");

/** 失敗したら、内容を付けて止める。 */
function expect(condition: boolean, message: string): void {
	if (!condition) {
		throw new Error(message);
	}
}

/** 入っている依存を作る。 */
function place(name: string, version: string): void {
	const folder = join(app, "node_modules", name);

	mkdirSync(folder, { recursive: true });
	writeFileSync(join(folder, "package.json"), JSON.stringify({ name, version }));
}

/** 更新を 1 回実行し、標準出力と標準エラーを返す。 */
function update(): { stdout: string; stderr: string } {
	const result = spawnSync(ruvo, ["update", "--package-manager", "npm"], {
		cwd: app,
		encoding: "utf8",
		env: {
			...process.env,
			PATH: `${bin}${delimiter}${process.env.PATH}`,
			RUVO_SOURCE: join(work, "no-source"),
			RUVO_LANG: "en",
			RUVO_NO_UPDATE: "1",
		},
	});

	expect(result.status === 0, `update が失敗しました\n${result.stdout}${result.stderr}`);
	return result;
}

try {
	mkdirSync(app, { recursive: true });
	mkdirSync(bin);
	writeFileSync(join(app, "tsconfig.json"), "{}");
	writeFileSync(
		join(app, "package.json"),
		'{ "ruvoSdk": "cli", "dependencies": { "ruvo": "npm:@ruvodev/core@0.0.1", "moved": "^1.0.0", "kept": "^1.0.0" } }',
	);
	place("ruvo", "0.0.1");
	place("moved", "1.0.0");
	place("kept", "1.0.0");

	// `update` のときだけ 1 つの版を上げ、どの呼び出しでも余分な表示を出す npm の代わり。
	const npm = join(bin, "npm");

	writeFileSync(
		npm,
		`#!/bin/sh\necho npm-noise\nif [ "$1" = update ]; then echo '{"name":"moved","version":"1.1.0"}' > node_modules/moved/package.json; fi\n`,
	);
	chmodSync(npm, 0o755);

	const first = update();

	expect(first.stdout.trim() === "moved 1.0.0 → 1.1.0", `表示が違います: ${first.stdout}`);
	expect(!first.stderr.includes("npm-noise"), "道具の表示が残っています");

	const second = update();

	expect(second.stdout.trim() === "No packages were updated", `表示が違います: ${second.stdout}`);
	console.log("ok");
} finally {
	rmSync(work, { recursive: true, force: true });
}
