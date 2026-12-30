/**
 * 公開設定を使わないアプリと使うアプリを作り、check、test、build を続けて実行する。
 *
 * 値の更新、必須の値の不足、未登録の参照、変更のない再ビルドで、出力が正しいことを確かめる。
 * 秘密の値が混ざらないことは verify-secret-leak.ts で調べる。架空の値だけを使い、通信はしない。
 *
 * 使い方: node --experimental-strip-types scripts/verify-public-env.ts <ruvo の実行ファイル>
 */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/ruvo");
const work = mkdtempSync(join(tmpdir(), "ruvo-public-env-"));
const name = "RUVO_PUBLIC_API_URL";
const first = "https://first.example.invalid/";
const second = "https://second.example.invalid/";
const override = "https://override.example.invalid/";

/** CLI を実行する。公開値は、引数で渡したときだけ環境変数に入れる。 */
function ruvo(cwd: string, args: string[], value?: string): { status: number | null; output: string } {
	const env: NodeJS.ProcessEnv = { ...process.env, RUVO_HOME: join(work, "home"), RUVO_LANG: "en", RUVO_NO_UPDATE: "1" };

	delete env[name];

	if (value !== undefined) {
		env[name] = value;
	}

	const result = spawnSync(cli, args, { cwd, env, encoding: "utf8", timeout: 600_000 });

	return { status: result.status, output: result.stdout + result.stderr };
}

/** 成功するはずの呼び出し。 */
function succeed(cwd: string, args: string[], value?: string): void {
	const result = ruvo(cwd, args, value);

	assert.equal(result.status, 0, `ruvo ${args.join(" ")} が失敗しました\n${result.output}`);
}

/** 失敗し、原因の名前を示すはずの呼び出し。 */
function reject(cwd: string, args: string[], expected: string): void {
	const result = ruvo(cwd, args);

	assert.notEqual(result.status, 0, `ruvo ${args.join(" ")} が成功しました`);
	assert(result.output.includes(expected), `ruvo ${args.join(" ")} の診断に ${expected} がありません\n${result.output}`);
}

/** Web の配布物の、相対パスと中身。 */
function distribution(app: string): Map<string, string> {
	const root = join(app, "dist/web");
	const entries = readdirSync(root, { recursive: true, withFileTypes: true }).filter((entry) => entry.isFile());

	return new Map(entries
		.map((entry) => join(entry.parentPath, entry.name))
		.sort()
		.map((path) => [path.slice(root.length + 1), readFileSync(path, "latin1")]));
}

/** 配布物のどれかに値があるか。 */
function contains(files: Map<string, string>, value: string): boolean {
	return [...files.values()].some((data) => data.includes(value));
}

try {
	// 1. 公開設定を使わないアプリは、`.env` に誤りがあっても読まない。
	const plain = join(work, "plain");

	succeed(work, ["init", "plain"]);
	writeFileSync(join(plain, ".env"), "this is not a setting\n");

	for (const args of [["check"], ["test", "--expect", "Hello Ruvo"], ["build", "web"]]) {
		succeed(plain, args);
	}

	// 2. 公開設定を使うアプリ。
	const app = join(work, "app");
	const env = join(app, ".env");
	const source = join(app, "src/App.tsx");
	const screen = `import { Text, type JSXElement } from "ruvo";

export default function App(): JSXElement {
	return <Text>{import.meta.env.${name}}</Text>;
}
`;

	succeed(work, ["init", "app"]);
	writeFileSync(join(app, "ruvo.config.ts"), `import { defineConfig } from "ruvo/config";

export default defineConfig({
	publicEnv: ["${name}"],
	secretEnv: [],
});
`);
	writeFileSync(source, screen);
	writeFileSync(env, `${name}=${first}\n`);

	for (const args of [["check"], ["test", "--expect", first], ["build", "web"]]) {
		succeed(app, args);
	}

	const initial = distribution(app);

	assert(contains(initial, first), "公開値が配布物にありません");

	// 変更のない再ビルドは、同じ配布物になる。
	succeed(app, ["build", "web"]);
	assert.deepEqual(distribution(app), initial, "変更のない再ビルドで配布物が変わりました");

	// 値を変えたら、前の値を残さない。
	writeFileSync(env, `${name}=${second}\n`);
	succeed(app, ["test", "--expect", second]);
	succeed(app, ["build", "web"]);
	const updated = distribution(app);

	assert(contains(updated, second) && !contains(updated, first), "古い公開値が配布物に残っています");

	// 環境変数は `.env` より優先する。
	succeed(app, ["build", "web"], override);
	const overridden = distribution(app);

	assert(contains(overridden, override) && !contains(overridden, second), "環境変数の値が使われていません");

	// 値を元に戻すと、最初と同じ配布物になる。
	writeFileSync(env, `${name}=${first}\n`);
	succeed(app, ["build", "web"]);
	assert.deepEqual(distribution(app), initial, "値を戻しても最初の配布物と同じになりません");

	// 3. 値がなければ止まる。開発用の値では補わない。
	writeFileSync(env, "");
	writeFileSync(join(app, ".env.local"), `${name}=${first}\n`);

	for (const args of [["check"], ["test"], ["build", "web"]]) {
		reject(app, args, name);
	}

	// 4. 登録していない名前は、値があっても参照できない。
	writeFileSync(env, `${name}=${first}\nRUVO_PUBLIC_OTHER=${second}\n`);
	writeFileSync(source, screen.replace(name, "RUVO_PUBLIC_OTHER"));

	for (const args of [["check"], ["build", "web"]]) {
		reject(app, args, "RUVO_PUBLIC_OTHER");
	}
} finally {
	rmSync(work, { recursive: true, force: true });
}

console.log("公開設定の有無、更新、不足、未登録の参照を確認しました");
