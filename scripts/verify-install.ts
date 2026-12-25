/**
 * scripts/install.ts で導入した `velix` が、空のフォルダーを初期化して検査できるか調べる。
 */
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

/** 作業用のフォルダーで `velix` を実行し、失敗を例外にする。 */
function velix(cwd: string, ...args: string[]): void {
	const result = spawnSync("velix", args, { cwd, stdio: "inherit" });

	if (result.status !== 0) {
		throw new Error(`velix ${args.join(" ")} が失敗しました`);
	}
}

const work = mkdtempSync(join(tmpdir(), "velix-install-"));

try {
	velix(work, "init");

	for (const file of ["src/App.tsx", "tsconfig.json", "package.json", "types/velix/index.ts"]) {
		if (!existsSync(join(work, file))) {
			throw new Error(`${file} が作られていません`);
		}
	}

	velix(work, "check");
} finally {
	rmSync(work, { recursive: true, force: true });
}

console.log("導入と初期化を確認しました");
