/**
 * npm の `ruvo` に入るファイルと、最初の `ruvo check` が部品を node_modules に入れることを調べる。
 */
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

/** コマンドを実行して標準出力を返し、失敗は例外にする。 */
function run(cwd: string, command: string, ...args: string[]): string {
	const result = spawnSync(command, args, { cwd, encoding: "utf8" });

	if (result.status !== 0) {
		throw new Error(`${command} ${args.join(" ")} が失敗しました\n${result.stderr}`);
	}

	return result.stdout;
}

const source = fileURLToPath(new URL("../packages/ruvo/", import.meta.url));
const [packed] = JSON.parse(run(source, "npm", "pack", "--dry-run", "--json")) as [
	{ files: { path: string }[] },
];

for (const { path } of packed.files) {
	if (!/^(bin|src)\/|^(package\.json|README\.md|LICENSE)$/.test(path)) {
		throw new Error(`公開しないファイルが入っています: ${path}`);
	}
}

const work = mkdtempSync(join(tmpdir(), "ruvo-package-"));

try {
	const root = join(work, "app");

	run(work, "ruvo", "init", "app");

	if (existsSync(join(root, "types"))) {
		throw new Error("types フォルダーが作られています");
	}

	if (existsSync(join(root, "node_modules"))) {
		throw new Error("init が node_modules を作っています");
	}

	const app = JSON.parse(readFileSync(join(root, "package.json"), "utf8")) as {
		dependencies?: Record<string, string>;
	};

	if (!app.dependencies?.ruvo?.startsWith("npm:@ruvodev/core@")) {
		throw new Error("package.json の依存に ruvo がありません");
	}

	run(root, "ruvo", "check");

	if (!existsSync(join(root, "node_modules/ruvo/src/index.ts"))) {
		throw new Error("node_modules/ruvo がありません");
	}
} finally {
	rmSync(work, { recursive: true, force: true });
}

console.log("npm パッケージと初期化を確認しました");
