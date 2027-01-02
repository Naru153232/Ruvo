/**
 * `ruvo check --fix` が旧形式の ruvo.config.ts を移行することを確かめる。
 * 架空の値だけを一時フォルダーに置き、通信はしない。
 *
 * 使い方: node --experimental-strip-types scripts/verify-config-migration.ts <ruvo の実行ファイル>
 */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

/** 移行の前後で照合する項目。 */
type Section = { appId?: string; name?: string; signing?: Record<string, string> };
type Settings = {
	appId?: string;
	ios?: Section;
	android?: Section;
	macos?: Section;
	windows?: Section;
	signing?: { ios?: unknown; macos?: unknown };
	publicEnv?: string[];
	secretEnv?: string[];
};

const repository = resolve(import.meta.dirname, "..");
const cli = resolve(process.argv[2] ?? join(repository, "target/release/ruvo"));
const work = mkdtempSync(join(tmpdir(), "ruvo-config-migration-"));
const app = join(work, "app");
const config = join(app, "ruvo.config.ts");
const comments = ["// 手書きの先頭コメント", "// 公開してよい名前", "/* 署名の担当者 */"];
const unlisted = ["UNLISTED_SECRET", "RUVO_PUBLIC_UNLISTED", "dummy-unlisted-secret", "dummy-unlisted-public"];

const legacy = `${comments[0]}
import { defineConfig } from "ruvo/config";

export default defineConfig({
	appId: "com.example.legacy",
	ios: { appId: "com.example.ios", signing: { teamId: "EXPLICIT01" } },
	windows: { name: "Windows Counter" },
	${comments[1]}
	publicEnv: ["RUVO_PUBLIC_LABEL"],
	secretEnv: ["LEGACY_LABEL"],
	signing: {
		ios: {
			${comments[2]}
			teamId: "OLDTEAM001",
			appleId: "dev@example.com",
		},
		macos: { identity: "Developer ID Application: Example" },
	},
});
`;

/** 更新と依存の導入を止めた状態で、ruvo check を実行する。 */
function check(...extra: string[]): void {
	const result = spawnSync(cli, ["check", "--root", app, ...extra], {
		cwd: work,
		env: {
			...process.env,
			RUVO_HOME: join(work, "home"),
			RUVO_LANG: "en",
			RUVO_NO_UPDATE: "1",
			RUVO_NO_INSTALL: "1",
			RUVO_NO_CONSOLIDATE: "1",
		},
		encoding: "utf8",
		timeout: 600_000,
	});
	const output = result.stdout + result.stderr;

	assert.ifError(result.error);
	assert.equal(result.status, 0, `ruvo check ${extra.join(" ")} が失敗しました\n${output}`);

	for (const value of unlisted.filter((item) => item.startsWith("dummy-"))) {
		assert(!output.includes(value), "診断に .env の値が含まれています");
	}
}

/** 設定はリテラルだけなので、defineConfig を置き換えた写しを読み込んで値を調べる。 */
async function load(source: string): Promise<Settings> {
	const copy = join(work, "evaluated.mts");
	const body = source.replace(/^import .*"ruvo\/config";$/m, "const defineConfig = (value: unknown) => value;");

	writeFileSync(copy, body);
	const module: { default: Settings } = await import(pathToFileURL(copy).href);

	return module.default;
}

/** カウンターの画面を写し、SDK はこのリポジトリのものを参照する。 */
function prepare(): void {
	const example = join(repository, "examples/counter");

	cpSync(join(example, "src"), join(app, "src"), { recursive: true });

	const tsconfig = JSON.parse(readFileSync(join(example, "tsconfig.json"), "utf8"));

	delete tsconfig.compilerOptions.paths;
	writeFileSync(join(app, "tsconfig.json"), JSON.stringify(tsconfig, null, "\t"));
	mkdirSync(join(app, "node_modules"));
	symlinkSync(join(repository, "packages/ruvo"), join(app, "node_modules/ruvo"), "junction");

	writeFileSync(config, legacy);
	writeFileSync(join(app, ".env"), `LEGACY_LABEL=dummy-listed
RUVO_PUBLIC_LABEL=dummy-public
${unlisted[0]}=${unlisted[2]}
${unlisted[1]}=${unlisted[3]}
`);
}

try {
	prepare();

	// --fix を付けない検査は、設定を書き換えない。
	check();
	assert.equal(readFileSync(config, "utf8"), legacy);

	check("--fix");
	const fixed = readFileSync(config, "utf8");
	const settings = await load(fixed);

	assert.equal(settings.appId, undefined, "トップレベルの appId が残っています");
	assert.equal(settings.ios?.appId, "com.example.ios");

	for (const target of ["android", "macos", "windows"] as const) {
		assert.equal(settings[target]?.appId, "com.example.legacy", `${target}.appId がありません`);
	}

	assert.equal(settings.windows?.name, "Windows Counter");
	assert.equal(settings.signing?.ios, undefined, "signing.ios が残っています");
	assert.deepEqual(settings.ios?.signing, { teamId: "EXPLICIT01", appleId: "dev@example.com" });
	assert.deepEqual(settings.macos?.signing ?? settings.signing?.macos, {
		identity: "Developer ID Application: Example",
	});
	assert.deepEqual(settings.publicEnv, ["RUVO_PUBLIC_LABEL"]);
	assert.deepEqual(settings.secretEnv, ["LEGACY_LABEL"]);

	for (const comment of comments) {
		assert(fixed.includes(comment), `コメントが消えています: ${comment}`);
	}

	for (const text of [...unlisted, "dummy-listed", "dummy-public"]) {
		assert(!fixed.includes(text), "設定に .env の名前か値が追加されています");
	}

	// 移行後の設定は検査を通り、もう一度直しても 1 バイトも変わらない。
	check();
	const before = readFileSync(config);

	check("--fix");
	assert(readFileSync(config).equals(before), "2 回目の --fix で内容が変わりました");
	console.log("config migration: ok");
} finally {
	rmSync(work, { recursive: true, force: true });
}
