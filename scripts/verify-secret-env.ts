/**
 * 互換用の設定名は明示したものだけをアプリに渡す。登録の取り消しも確かめる。
 * 架空の値だけを使い、通信はしない。
 *
 * 使い方: node --experimental-strip-types scripts/verify-secret-env.ts <ruvo の実行ファイル>
 */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/ruvo");
const work = mkdtempSync(join(tmpdir(), "ruvo-secret-env-"));
const app = join(work, "app");
const name = "LEGACY_LABEL";
const listed = "dummy-listed-value";
const unlisted = "dummy-unlisted-value";
const processValue = "dummy-process-value";

/** CLI を実行し、値を診断に含めず、未登録なら原因の名前を示すことを調べる。 */
function ruvo(cwd: string, args: string[], rejected?: string): string {
	const env: NodeJS.ProcessEnv = { ...process.env, RUVO_HOME: join(work, "home"), RUVO_LANG: "en", RUVO_NO_UPDATE: "1" };

	delete env[name];

	const result = spawnSync(cli, args, {
		cwd,
		env: { ...env, PROCESS_LABEL: processValue },
		encoding: "utf8",
		timeout: 600_000,
	});
	const output = result.stdout + result.stderr;

	assert.ifError(result.error);
	for (const value of [listed, unlisted, processValue]) {
		assert(!output.includes(value), "診断に値が含まれています");
	}

	if (rejected) {
		assert.notEqual(result.status, 0, `未登録の ${rejected} を読めました`);
		assert(output.includes(rejected), `未登録の名前が診断にありません\n${output}`);
	} else {
		assert.equal(result.status, 0, `ruvo ${args.join(" ")} が失敗しました\n${output}`);
	}

	return output;
}

/** 以前に作ったアプリのように、設定を省く場合も用意する。 */
function configure(fields: string): void {
	writeFileSync(join(app, "ruvo.config.ts"), `import { defineConfig } from "ruvo/config";

export default defineConfig({ ${fields} });
`);
}

/** アプリから設定値を直接参照するか、名前を指定して読み込む。 */
function screen(key: string, named = false): void {
	writeFileSync(join(app, "src/App.tsx"), `import { Text, type JSXElement } from "ruvo";
${named ? `import { ${key} as label } from "ruvo/env";` : ""}
export default function App(): JSXElement {
	return <Text>{${named ? "label" : `import.meta.env.${key}`}}</Text>;
}
`);
}

try {
	ruvo(work, ["init", "app"]);
	const template = readFileSync(join(app, "ruvo.config.ts"), "utf8");

	assert(template.includes("publicEnv: []") && template.includes("secretEnv: []"));
	writeFileSync(join(app, ".env"), `${name}=${listed}\nOTHER_LABEL=${unlisted}\n`);

	configure("");
	screen(name);
	ruvo(app, ["build", "web"], name);
	configure('publicEnv: ["RUVO_PUBLIC_UNUSED"]');
	screen("PROCESS_LABEL", true);
	ruvo(app, ["build", "web"], "PROCESS_LABEL");

	configure(`secretEnv: ["${name}"]`);
	screen(name);
	const output = ruvo(app, ["build", "web"]);

	assert(output.includes(name), "埋め込みの警告がありません");

	const root = join(app, "dist/web");
	const files = readdirSync(root, { recursive: true, withFileTypes: true })
		.filter((entry) => entry.isFile())
		.map((entry) => readFileSync(join(entry.parentPath, entry.name), "latin1"));

	assert(files.some((data) => data.includes(listed)), "登録して参照した値が配布物にありません");
	for (const value of [unlisted, processValue]) {
		assert(!files.some((data) => data.includes(value)), "未登録の値が配布物にあります");
	}

	screen(name, true);
	ruvo(app, ["check"]);
	const path = join(app, "src/ruvo-env.d.ts");
	const types = readFileSync(path, "utf8");

	assert(types.includes(`export const ${name}: string;`), "型の宣言に名前がありません");
	assert(!types.includes(listed) && !types.includes("OTHER_LABEL"), "型の宣言に値か未登録の名前があります");

	configure("");
	ruvo(app, ["build", "web"], name);
	assert(!readFileSync(path, "utf8").includes(name), "登録を外した名前が残っています");
} finally {
	rmSync(work, { recursive: true, force: true });
}
