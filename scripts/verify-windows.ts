/**
 * Windows の同梱版を検査する。`velix build windows` の出力先を引数に取る。まだ一度も実行していない。
 *
 * - 必要なファイルがそろい、開発用の接続が残っていないことを確かめる
 * - 同梱ファイルがなければ、起動せずに失敗することを確かめる
 * - `--window` を付けると実際にウィンドウを開き、すぐに終わらないことを確かめる
 *
 * データは一時フォルダに保存し、利用者の保存先には触れない。
 */
import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { copyFileSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as wait } from "node:timers/promises";

/** 実行ファイルの名前。CLI の `platform/desktop.rs` が決める。 */
const EXECUTABLE = "Velix.exe";
/** ウィンドウを開いたまま待つ時間（ミリ秒）。 */
const OPEN_TIME = 5000;
/** 同梱ファイルがないときに、配布版が終わるまで待つ時間（ミリ秒）。 */
const MISSING_TIME = 3000;

const [folder, option] = process.argv.slice(2);

assert.equal(process.platform, "win32", "Windows で実行してください");
assert(folder, "引数に Windows のビルド先を指定してください");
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

	assert.equal(binary.subarray(0, 2).toString("latin1"), "MZ", "実行ファイルの形式が違います");
	assert(application.name && application.identifier, "名前か識別子がありません");
	assert(read("application.js").length > 0, "application.js が空です");
	assert(Array.isArray(styles) && Array.isArray(assets), "resources.json の形が違います");

	for (const name of ["VELIX_TOKEN", "VELIX_DEV_URL"]) {
		assert(!binary.includes(name), "開発用の " + name + " が残っています");
	}
}

/**
 * 実行ファイルだけを別の場所に置き、同梱ファイルがないと失敗するか調べる。
 *
 * 配布版は理由をメッセージボックスで表示し、閉じられるまで終わらない。待っても終わらなければ、
 * 表示したものとみなして止める。
 */
function checkMissingFiles(temporary: string): void {
	const copy = join(temporary, EXECUTABLE);

	copyFileSync(executable, copy);
	const result = spawnSync(copy, { encoding: "utf8", timeout: MISSING_TIME });
	const isWaiting = result.error !== undefined && result.signal !== null;

	assert(isWaiting || (result.status !== null && result.status !== 0), String(result.error));
}

/** ウィンドウを開き、エラーを出さずに動き続けるか調べる。表示の内容は人が確認する。 */
async function checkWindow(temporary: string): Promise<void> {
	const app = spawn(executable, {
		env: { ...process.env, LOCALAPPDATA: temporary },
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

const temporary = mkdtempSync(join(tmpdir(), "velix-windows-"));

try {
	checkFiles();
	checkMissingFiles(temporary);

	if (option) {
		await checkWindow(temporary);
	}
} finally {
	rmSync(temporary, { recursive: true, force: true });
}

console.log("Windows の同梱版を検証しました", option ? "（ウィンドウの起動を含む）" : "");
