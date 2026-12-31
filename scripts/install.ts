/**
 * クローンした Ruvo を、この PC の `ruvo` コマンドとして使えるようにする。
 * npm に公開するまでの導入手順で、更新後にもう一度実行してもよい。
 * Rust がなければ、許可を得てから導入する。`--yes` を付けると確認を省く。
 */
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { delimiter, join } from "node:path";
import { createInterface } from "node:readline/promises";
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

/** コマンドが使えるかを調べる。 */
function exists(command: string): boolean {
	return spawnSync(`${command} --version`, { stdio: "ignore", shell: true }).status === 0;
}

/** `--yes` か、端末で `y` と答えたときだけ許可とする。 */
async function approve(): Promise<boolean> {
	if (process.argv.includes("--yes")) {
		return true;
	}

	if (!process.stdin.isTTY || !process.stdout.isTTY) {
		return false;
	}

	const prompt = createInterface({ input: process.stdin, output: process.stdout });
	const answer = await prompt.question("実行しますか? [y/N] ");

	prompt.close();
	return ["y", "yes"].includes(answer.trim().toLowerCase());
}

/** このスクリプトが加える前の PATH。`ruvo path` が追加の要否を判断するのに使う。 */
const originalPath = process.env.PATH ?? "";

/** Cargo がなければ、この OS の方法で rustup を導入する。 */
async function ensureRust(): Promise<void> {
	const cargoBin = join(process.env.CARGO_HOME ?? join(homedir(), ".cargo"), "bin");

	// 導入済みで端末を開き直していない場合にも見つける。
	process.env.PATH = `${process.env.PATH ?? ""}${delimiter}${cargoBin}`;

	if (exists("cargo")) {
		return;
	}

	const command =
		process.platform === "win32"
			? "winget install --id Rustlang.Rustup --exact"
			: "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y";

	console.log(`\nRust (cargo) がありません。次のコマンドで導入します:\n  ${command}`);

	if (!(await approve())) {
		console.error("導入しませんでした。https://rustup.rs から導入し、もう一度実行してください。");
		process.exit(1);
	}

	run(command, "https://rustup.rs から手動で導入してください。");
}

/** 次の開発版の名前。入れるたびに番号を増やす。CLI の `upgrade` と同じ形にする。 */
function devVersion(): string {
	const home = process.env.RUVO_HOME || join(homedir(), ".ruvo");
	const file = join(home, "dev-build");
	let number = 1;

	try {
		number += Number.parseInt(readFileSync(file, "utf8"), 10) || 0;
	} catch {
		// 初めて入れるときはファイルがない。
	}

	try {
		mkdirSync(home, { recursive: true });
		writeFileSync(file, String(number));
	} catch {
		// 番号を残せなくても、導入は続ける。
	}

	const commit = spawnSync("git", ["rev-parse", "--short", "HEAD"], { cwd: root, encoding: "utf8" });

	return commit.status === 0 ? `dev.${number} ${commit.stdout.trim()}` : `dev.${number}`;
}

await ensureRust();
run("npm ci --prefix packages/ruvo", "Node.js と npm を確認してください。");
process.env.RUVO_DEV_VERSION = devVersion();
run(
	"cargo install --locked --path crates/ruvo-cli",
	"Rust がない場合は https://rustup.rs から導入し、端末を開き直してください。",
);

const bin = join(process.env.CARGO_INSTALL_ROOT ?? process.env.CARGO_HOME ?? join(homedir(), ".cargo"), "bin");
const installed = join(bin, process.platform === "win32" ? "ruvo.exe" : "ruvo");

console.log("\n導入できました。アプリを作りたい場所で、次を実行してください。\n");
console.log("  ruvo init my-app");
console.log("  cd my-app");
console.log("  ruvo dev web\n");
if (existsSync(installed)) {
	// PATH になければ、許可を得てから追加する。
	spawnSync(installed, ["path", ...process.argv.slice(2).filter((arg) => arg === "--yes")], {
		stdio: "inherit",
		env: { ...process.env, PATH: originalPath },
	});
	// npm などで入れた `ruvo` が PATH にあれば、今入れたものにまとめる。
	spawnSync(installed, ["consolidate"], { stdio: "inherit", env: { ...process.env, PATH: originalPath } });
} else {
	console.log(`(${installed} が見当たりません。cargo の出力先の設定を確認してください)`);
}
