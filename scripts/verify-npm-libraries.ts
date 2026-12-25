/**
 * Node.js 向けの npm パッケージの読み込みと検査の表示を、合成したプロジェクトで確かめる。
 * パッケージは npm から取得しない。
 *
 * 使い方: node scripts/verify-npm-libraries.ts [ruvo の実行ファイル]
 */
import { execFileSync, spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import assert from "node:assert/strict";

const cli = resolve(process.argv[2] ?? "target/release/ruvo");
const scratch = mkdtempSync(join(tmpdir(), "ruvo-npm-libraries-"));
const project = join(scratch, "example");

/** プロジェクトの中にファイルを書く。途中のフォルダも作る。 */
function write(path: string, text: string): void {
	const file = join(project, path);

	mkdirSync(dirname(file), { recursive: true });
	writeFileSync(file, text);
}

try {
	execFileSync(cli, ["init", "example"], { cwd: scratch, stdio: "inherit" });
	write(
		"node_modules/plain/package.json",
		JSON.stringify({ name: "plain", version: "1.0.0", scripts: { postinstall: "node x.js" } }),
	);
	write(
		"node_modules/plain/index.js",
		'if (process.env.NODE_ENV !== "production") { require("./dev"); }\n' +
			'const Events = require("events");\n' +
			'module.exports = () => { fetch("https://example.com/a"); return new Events(); };\n',
	);
	write("node_modules/plain/dev.js", "module.exports = 1;\n");
	write(
		"src/App.tsx",
		'// @ts-ignore: 型定義のない CommonJS を読み込む確認。\nimport make from "plain";\n' +
			'import { Text } from "ruvo";\n\n' +
			"export default function App() {\n\treturn <Text>{typeof make}</Text>;\n}\n",
	);

	const checked = spawnSync(cli, ["check"], { cwd: project, encoding: "utf8" });

	assert.equal(checked.status, 0, checked.stderr);
	assert.match(checked.stderr, /Check this package: plain 1\.0\.0/);
	assert.match(checked.stderr, /example\.com/);
	assert.match(checked.stderr, /postinstall/);
	console.log("npm libraries: OK");
} finally {
	rmSync(scratch, { recursive: true, force: true });
}
