/**
 * WebSocket の接続と SDK の依頼を検証する。手元のサーバーと代役だけを使い、外部には接続しない。
 * 実行例: node --experimental-strip-types scripts/verify-websocket.ts
 */
import { spawnSync } from "node:child_process";

const root = new URL("..", import.meta.url);

/** 失敗したら、同じ終了番号で止める。 */
function run(command: string, args: string[], cwd: URL): void {
	const result = spawnSync(command, args, { cwd, stdio: "inherit" });

	if (result.status !== 0) {
		process.exit(result.status ?? 1);
	}
}

run("cargo", ["test", "-p", "velix-websocket"], root);
run(
	"node",
	["--experimental-strip-types", "--test", "test/websocket.test.ts"],
	new URL("packages/velix/", root),
);
console.log("WebSocket を検証しました");
