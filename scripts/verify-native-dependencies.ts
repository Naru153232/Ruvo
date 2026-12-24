/**
 * 外部ライブラリの指定と取得の処理を検証する。実際の Maven の取得には Gradle とネットワークが必要。
 * 実行例: node --experimental-strip-types scripts/verify-native-dependencies.ts
 */
import { spawnSync } from "node:child_process";

const result = spawnSync(
	"cargo", ["test", "-p", "velix-cli", "dependencies", "--", "--include-ignored"], { stdio: "inherit" },
);

process.exit(result.status ?? 1);
