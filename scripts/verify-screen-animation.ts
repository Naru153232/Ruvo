/**
 * Router の画面の出し方と戻るときの動きを確かめる。
 * 使い方: node --experimental-strip-types scripts/verify-screen-animation.ts
 */
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const sdk = fileURLToPath(new URL("../packages/ruvo", import.meta.url));
const result = spawnSync(
	process.execPath,
	["--experimental-strip-types", "--test", "test/screen-animation.test.ts"],
	{ cwd: sdk, stdio: "inherit" },
);

process.exit(result.status ?? 1);
