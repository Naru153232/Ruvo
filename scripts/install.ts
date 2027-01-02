/**
 * クローンした Ruvo を、この PC の `ruvo` コマンドとして使えるようにする。
 * npm に公開するまでの導入手順で、更新後にもう一度実行してもよい。
 * Rust がなければ、許可を得てから導入する。`--yes` を付けると確認を省く。
 */
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { delimiter, join } from "node:path";
import { createInterface } from "node:readline/promises";
import { fileURLToPath } from "node:url";
import { devVersion } from "./lib/dev-version.ts";

/** CLI がホストのビルドに使うので、クローンしたフォルダーは残しておく。 */
const root = fileURLToPath(new URL("..", import.meta.url));

/** 引数を別に渡す場合はシェルを通さず、失敗したらそこで終了する。 */
function run(command: string, missing: string, args?: string[]): void {
	const display = [command, ...(args ?? [])].join(" ");
	console.log(`\n> ${display}`);

	// Windows の npm は .cmd なのでシェルを通す。コマンドは固定の文字列だけを渡す。
	const result = spawnSync(command, args ?? [], { cwd: root, stdio: "inherit", shell: !args });

	if (result.status !== 0) {
		console.error(`\n失敗しました: ${display}\n${missing}`);
		process.exit(1);
	}
}

/** クローンで選ばれた版を明示する。rustup を経由しない cargo には指定しない。 */
function cargoToolchain(): string[] {
	const active = spawnSync("rustup", ["show", "active-toolchain"], { cwd: root, encoding: "utf8" });
	const name = active.status === 0 && active.stdout.trim().split(/\s+/)[0];
	if (!name) return [];

	const selector = `+${name}`;
	const probe = spawnSync("cargo", [selector, "--version"], { cwd: root, stdio: "ignore" });
	return probe.status === 0 ? [selector] : [];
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

await ensureRust();
run("npm ci --prefix packages/ruvo", "Node.js と npm を確認してください。");
process.env.RUVO_DEV_VERSION = devVersion(root, process.env.RUVO_HOME || join(homedir(), ".ruvo"));
run(
	"cargo",
	"Rust がない場合は https://rustup.rs から導入し、端末を開き直してください。",
	[...cargoToolchain(), "install", "--locked", "--path", "crates/ruvo-cli"],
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
