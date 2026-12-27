/**
 * 部品の開閉の動きと下に開くメニューを確かめる。
 * 使い方: node --experimental-strip-types scripts/verify-motion-parts.ts
 */
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const sdk = fileURLToPath(new URL("../packages/ruvo", import.meta.url));
const result = spawnSync(
	process.execPath,
	["--experimental-strip-types", "--test", "test/motion.test.ts"],
	{ cwd: sdk, stdio: "inherit" },
);

process.exit(result.status ?? 1);
