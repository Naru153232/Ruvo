/**
 * 導入済みの `ruvo init <名前>` が、フォルダーを作って Hello Ruvo のアプリを置くか調べる。
 */
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

/** 指定のフォルダーで `ruvo` を実行し、失敗を例外にする。 */
function ruvo(cwd: string, ...args: string[]): void {
	const result = spawnSync("ruvo", args, { cwd, stdio: "inherit" });

	if (result.status !== 0) {
		throw new Error(`ruvo ${args.join(" ")} が失敗しました`);
	}
}

const work = mkdtempSync(join(tmpdir(), "ruvo-init-"));

try {
	const root = join(work, "test_ruvo_app");

	ruvo(work, "init", "test_ruvo_app");

	if (!readFileSync(join(root, "src/App.tsx"), "utf8").includes("Hello Ruvo")) {
		throw new Error("Hello Ruvo の画面がありません");
	}

	ruvo(root, "check");
} finally {
	rmSync(work, { recursive: true, force: true });
}

console.log("名前を指定した初期化を確認しました");
