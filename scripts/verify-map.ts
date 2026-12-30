// MapView の確認: 提供元の切り替えと、タイル画像の地図。
// 実行: node --experimental-strip-types scripts/verify-map.ts
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root: string = join(dirname(fileURLToPath(import.meta.url)), "..");
const read = (path: string): string => readFileSync(join(root, path), "utf8");

/** 失敗したら、そこで止める。 */
function run(command: string, args: string[]): void {
	const result = spawnSync(command, args, { cwd: root, stdio: "inherit" });

	if (result.status !== 0) {
		process.exit(result.status ?? 1);
	}
}

for (const [path, text] of [
	["packages/ruvo/package.json", '"./map-tiles"'],
	["crates/ruvo-compiler/src/sdk.rs", '"ruvo/map-tiles"'],
	["crates/ruvo-compiler/src/package.rs", 'module.id == "ruvo/map-tiles"'],
]) {
	if (!read(path!).includes(text!)) {
		console.error(`${path}: ${text} がありません`);
		process.exit(1);
	}
}

run("node", ["--experimental-strip-types", "--test", "packages/ruvo/test/native-pages.test.ts"]);
run("cargo", ["test", "-p", "ruvo-compiler", "--test", "features"]);
console.log("MapView: OK。画面と実機、Google の鍵を使う表示は別に確認してください。");
