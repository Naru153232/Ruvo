/**
 * `ruvo init` の最初の画面に、見出しとウェブページを開くボタンがあるか調べる。
 */
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

/** 指定のフォルダーで `ruvo` を実行し、失敗を例外にする。 */
function ruvo(cwd: string, ...args: string[]): void {
	const env = { ...process.env, RUVO_LANG: "ja" };
	const result = spawnSync("ruvo", args, { cwd, env, stdio: "inherit" });

	if (result.status !== 0) {
		throw new Error(`ruvo ${args.join(" ")} が失敗しました`);
	}
}

const work = mkdtempSync(join(tmpdir(), "ruvo-screen-"));

try {
	const root = join(work, "app");

	ruvo(work, "init", "app");
	ruvo(root, "check");

	for (const text of ["Hello Ruvo", "ウェブサイトを開く"]) {
		ruvo(root, "test", "--size", "390x844", "--expect", text);
	}
} finally {
	rmSync(work, { recursive: true, force: true });
}

console.log("最初の画面を確認しました");
