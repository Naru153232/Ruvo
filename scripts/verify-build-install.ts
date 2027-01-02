/**
 * `ruvo build <対象> --install` の確認。実機を 1 台つないで実行する。
 *
 * 使い方: node scripts/verify-build-install.ts <ios|android> <アプリのフォルダー>
 */
import { spawnSync } from "node:child_process";

const [platform, root] = process.argv.slice(2);

if ((platform !== "ios" && platform !== "android") || root === undefined) {
	console.error("usage: node scripts/verify-build-install.ts <ios|android> <app folder>");
	process.exit(2);
}

const result = spawnSync(
	"cargo",
	["run", "-p", "ruvo-cli", "--", "build", platform, "--root", root, "--install"],
	{ stdio: "inherit" },
);

process.exit(result.status ?? 1);
