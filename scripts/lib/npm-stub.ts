/**
 * 検証で使う `npm` の代役。verify.sh が PATH の先頭に置く。
 * 生成した一時アプリの `npm install` では、公開中の版を取得せず、この作業ツリーの SDK を
 * 置く。それ以外の指示は本物の npm に渡す。
 */
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, symlinkSync } from "node:fs";
import { join } from "node:path";

const args = process.argv.slice(2);
const source = process.env.RUVO_VERIFY_SOURCE!;

/** 今のフォルダーが、`ruvo` に依存するアプリか調べる。 */
function isApp(): boolean {
	if (!existsSync("package.json")) {
		return false;
	}

	const manifest = JSON.parse(readFileSync("package.json", "utf8"));

	return String(manifest.dependencies?.ruvo ?? "").startsWith("npm:@ruvodev/core@");
}

// 手元の代わりの公開先を指定した検査は、本物の npm の動きを調べるのでそのまま渡す。
const local = process.env.npm_config_registry?.startsWith("http://127.0.0.1:") ?? false;

if (!local && args.length === 1 && args[0] === "install" && isApp()) {
	mkdirSync("node_modules", { recursive: true });

	for (const [name, path] of [
		["ruvo", "packages/ruvo"],
		["typescript", "packages/ruvo/node_modules/typescript"],
	]) {
		const link = join("node_modules", name);

		if (!existsSync(link)) {
			symlinkSync(join(source, path), link, "junction");
		}
	}
} else {
	const result = spawnSync(process.env.RUVO_VERIFY_NPM!, args, { stdio: "inherit" });

	process.exit(result.status ?? 1);
}
