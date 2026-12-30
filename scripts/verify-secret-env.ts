/**
 * 設定を足さずに、コードが参照した `.env` の値だけが配布物に入ることを確かめる。
 *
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
const name = "DUMMY_SECRET_KEY";
const listed = "dummy-listed-value";
const unlisted = "dummy-unlisted-value";

/** CLI を実行し、成功を確かめて出力を返す。 */
function ruvo(cwd: string, args: string[]): string {
	const env: NodeJS.ProcessEnv = { ...process.env, RUVO_HOME: join(work, "home"), RUVO_LANG: "en", RUVO_NO_UPDATE: "1" };

	delete env[name];

	const result = spawnSync(cli, args, { cwd, env, encoding: "utf8", timeout: 600_000 });
	const output = result.stdout + result.stderr;

	assert.equal(result.status, 0, `ruvo ${args.join(" ")} が失敗しました\n${output}`);

	return output;
}

try {
	const app = join(work, "app");

	ruvo(work, ["init", "app"]);
	writeFileSync(join(app, "src/App.tsx"), `import { Text, type JSXElement } from "ruvo";

export default function App(): JSXElement {
	return <Text>{import.meta.env.${name}}</Text>;
}
`);
	writeFileSync(join(app, ".env"), `${name}=${listed}\nOTHER_KEY=${unlisted}\n`);

	const output = ruvo(app, ["build", "web"]);

	assert(output.includes(name), "埋め込みの警告がありません");
	assert(!output.includes(listed), "出力に値が含まれています");

	const root = join(app, "dist/web");
	const files = readdirSync(root, { recursive: true, withFileTypes: true })
		.filter((entry) => entry.isFile())
		.map((entry) => readFileSync(join(entry.parentPath, entry.name), "latin1"));

	assert(files.some((data) => data.includes(listed)), "参照した値が配布物にありません");
	assert(!files.some((data) => data.includes(unlisted)), "参照していない値が配布物にあります");

	// `ruvo/env` からの読み込みと、生成する型の宣言。
	writeFileSync(join(app, "src/App.tsx"), `import { Text, type JSXElement } from "ruvo";
import { ${name} as key } from "ruvo/env";

export default function App(): JSXElement {
	return <Text>{key}</Text>;
}
`);
	ruvo(app, ["check"]);

	const types = readFileSync(join(app, "src/ruvo-env.d.ts"), "utf8");

	assert(types.includes(`export const ${name}: string;`), "型の宣言に名前がありません");
	assert(!types.includes(listed), "型の宣言に値があります");
} finally {
	rmSync(work, { recursive: true, force: true });
}
