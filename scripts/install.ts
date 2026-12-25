/**
 * クローンした Velix を、この PC の `velix` コマンドとして使えるようにする。
 * npm に公開するまでの導入手順で、更新後にもう一度実行してもよい。
 */
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

/** CLI がホストのビルドに使うので、クローンしたフォルダーは残しておく。 */
const root = fileURLToPath(new URL("..", import.meta.url));

/** リポジトリのルートで実行し、失敗したらそこで終了する。 */
function run(command: string, missing: string): void {
	console.log(`\n> ${command}`);

	// Windows の npm は .cmd なのでシェルを通す。コマンドは固定の文字列だけを渡す。
	const result = spawnSync(command, { cwd: root, stdio: "inherit", shell: true });

	if (result.status !== 0) {
		console.error(`\n失敗しました: ${command}\n${missing}`);
		process.exit(1);
	}
}

run("npm ci --prefix packages/velix", "Node.js と npm を確認してください。");
run(
	"cargo install --locked --path crates/velix-cli",
	"Rust がない場合は https://rustup.rs から導入し、端末を開き直してください。",
);

const bin = join(process.env.CARGO_INSTALL_ROOT ?? process.env.CARGO_HOME ?? join(homedir(), ".cargo"), "bin");
const installed = join(bin, process.platform === "win32" ? "velix.exe" : "velix");

console.log("\n導入できました。アプリを作りたい空のフォルダーで、次を実行してください。\n");
console.log("  velix init");
console.log("  velix dev web\n");
console.log(`velix が見つからない場合は ${bin} を PATH に追加してください。`);

if (!existsSync(installed)) {
	console.log(`(${installed} が見当たりません。cargo の出力先の設定を確認してください)`);
}
