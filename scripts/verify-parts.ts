/**
 * 部品の中の部分への classNames と styles の指定を確かめる。
 * 使い方: node --experimental-strip-types scripts/verify-parts.ts
 */
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const sdk = fileURLToPath(new URL("../packages/ruvo", import.meta.url));
const result = spawnSync(
	process.execPath,
	["--experimental-strip-types", "--test", "test/parts.test.ts"],
	{ cwd: sdk, stdio: "inherit" },
);

process.exit(result.status ?? 1);
