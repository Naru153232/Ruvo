/**
 * Linux の同梱版を検査する。`velix build linux` の出力先を引数に取る。
 *
 * - 必要なファイルがそろい、開発用の接続が残っていないことを確かめる
 * - 同梱ファイルがなければ、理由を表示して終わることを確かめる
 * - `--window` を付けると実際にウィンドウを開き、すぐに終わらないことを確かめる
 *
 * データは一時フォルダに保存し、利用者の保存先には触れない。
 */
import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { accessSync, constants, copyFileSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as wait } from "node:timers/promises";

/** 実行ファイルの名前。CLI の `platform/desktop.rs` が決める。 */
const EXECUTABLE = "Velix";
/** ウィンドウを開いたまま待つ時間（ミリ秒）。 */
const OPEN_TIME = 5000;

const [folder, option] = process.argv.slice(2);

assert.equal(process.platform, "linux", "Linux で実行してください");
assert(folder, "引数に Linux のビルド先を指定してください");
assert(option === undefined || option === "--window", "指定できるのは --window だけです");

const root = resolve(folder);
const executable = join(root, EXECUTABLE);

/** アプリの名前、コード、素材と、開発用の接続がないことを調べる。 */
function checkFiles(): void {
	const resources = join(root, "resources");
	const read = (name: string) => readFileSync(join(resources, name), "utf8");
	const application = JSON.parse(read("application.json"));
	const { styles, assets } = JSON.parse(read("resources.json").split("\n", 1)[0]!);
	const binary = readFileSync(executable);

	accessSync(executable, constants.X_OK);
	assert(application.name && application.identifier, "名前か識別子がありません");
	assert(read("application.js").length > 0, "application.js が空です");
	assert(Array.isArray(styles) && Array.isArray(assets), "resources.json の形が違います");

	for (const name of ["VELIX_TOKEN", "VELIX_DEV_URL"]) {
		assert(!binary.includes(name), "開発用の " + name + " が残っています");
	}
}

/** 実行ファイルだけを別の場所に置き、同梱ファイルがないことを伝えて失敗するか調べる。 */
function checkMissingFiles(temporary: string): void {
	const copy = join(temporary, EXECUTABLE);

	copyFileSync(executable, copy);
	const result = spawnSync(copy, { encoding: "utf8", timeout: 10000 });

	assert.equal(result.error, undefined);
	assert.notEqual(result.status, 0);
	assert(process.env.WAYLAND_DISPLAY || process.env.DISPLAY
		? result.stderr.includes("同梱ファイルを読み込めません")
		: result.stderr.includes("画面に接続できません"), result.stderr);
}

/** ウィンドウを開き、エラーを出さずに動き続けるか調べる。表示の内容は人が確認する。 */
async function checkWindow(temporary: string): Promise<void> {
	const app = spawn(executable, {
		env: { ...process.env, XDG_DATA_HOME: temporary },
		stdio: ["ignore", "ignore", "pipe"],
	});
	let messages = "";
	let failure: Error | undefined;

	app.stderr.setEncoding("utf8").on("data", (text: string) => {
		messages += text;
	});
	app.on("error", (error) => {
		failure = error;
	});

	try {
		await wait(OPEN_TIME);
		assert.equal(failure, undefined);
		assert(app.exitCode === null && app.signalCode === null, "すぐに終わりました\n" + messages);
		assert(!messages.includes("[error]"), messages);
	} finally {
		app.kill();
	}
}

const temporary = mkdtempSync(join(tmpdir(), "velix-linux-"));

try {
	checkFiles();
	checkMissingFiles(temporary);

	if (option) {
		await checkWindow(temporary);
	}
} finally {
	rmSync(temporary, { recursive: true, force: true });
}

console.log("Linux の同梱版を検証しました", option ? "（ウィンドウの起動を含む）" : "");
