/**
 * Linux の開発版のウィンドウを操作して検査する。引数に `ruvo` の実行ファイルを指定する。
 *
 * - カウンターの一時コピーを `ruvo dev linux` で開き、増減とリセット、コード更新、
 *   型エラーからの復旧、大きさの変更、終了を順に確かめる
 * - 画面の一致と差分は画素で比べ、撮った画像は目で確認できるように残す
 * - X11 の画面 (`DISPLAY`) と xdotool、ImageMagick (`import`) が必要。画面がなければ
 *   `xvfb-run` の中で実行する。ウィンドウは動かせるので、ウィンドウマネージャーも起動しておく
 */
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as wait } from "node:timers/promises";

/** 開発用ホストの初回のビルドを含めて、接続を待つ上限（ミリ秒）。 */
const START_TIMEOUT = 600000;
/** 操作や保存の後、画面が変わるのを待つ時間（ミリ秒）。 */
const SETTLE = 2000;

assert.equal(process.platform, "linux", "Linux で実行してください");
assert(process.env.DISPLAY, "X11 の DISPLAY が必要です");
const [cli] = process.argv.slice(2);

assert(cli, "引数に ruvo の実行ファイルを指定してください");

const work = mkdtempSync(join(tmpdir(), "ruvo-linux-ui-"));
const app = join(work, "counter");
const source = join(app, "src/App.tsx");

cpSync("examples/counter/src", join(app, "src"), { recursive: true });
cpSync("examples/counter/tsconfig.json", join(app, "tsconfig.json"));
mkdirSync(join(work, "node_modules"));
symlinkSync(resolve("packages/ruvo"), join(work, "node_modules/ruvo"));
const original = readFileSync(source, "utf8");
const server = spawn(resolve(cli), ["dev", "linux", "--root", app], {
	env: { ...process.env, RUVO_SOURCE: resolve("."), XDG_DATA_HOME: join(work, "data") },
	stdio: ["ignore", "pipe", "pipe"],
});
let log = "";

for (const stream of [server.stdout, server.stderr]) {
	stream.setEncoding("utf8").on("data", (text: string) => {
		log += text;
	});
}

/** 開発サーバーの出力に `text` が現れるまで待つ。 */
async function expect(text: string, timeout = 60000): Promise<void> {
	const until = Date.now() + timeout;

	while (!log.includes(text)) {
		assert(Date.now() < until && server.exitCode === null, text + " がありません\n" + log);
		await wait(200);
	}

	await wait(SETTLE);
}

/** xdotool を実行し、出力を返す。 */
function xdotool(...args: string[]): string {
	return execFileSync("xdotool", args, { encoding: "utf8" }).trim();
}

/** ウィンドウの中身を撮り、画素の並びの指紋を返す。 */
function capture(window: string, name: string): string {
	const file = join(work, name + ".png");

	execFileSync("import", ["-window", window, file]);
	return execFileSync("identify", ["-format", "%#", file], { encoding: "utf8" });
}

/** ウィンドウの左上から数えた位置を押す。 */
async function click(window: string, x: number, y: number): Promise<void> {
	xdotool("mousemove", "--window", window, String(x), String(y), "click", "1");
	await wait(SETTLE);
}

try {
	await expect("frame drawn: linux", START_TIMEOUT);
	const window = xdotool("search", "--onlyvisible", "--name", "^Ruvo$").split("\n")[0]!;
	const initial = capture(window, "initial");

	// 800 × 600 の中央に並ぶ「＋」「−」「リセット」を押す。
	await click(window, 438, 369);
	await click(window, 438, 369);
	const two = capture(window, "two");

	assert.notEqual(two, initial, "増加が画面に出ていません");
	await click(window, 362, 369);
	assert.notEqual(capture(window, "one"), two, "減少が画面に出ていません");
	await click(window, 400, 439);
	assert.equal(capture(window, "reset"), initial, "リセットで最初の画面に戻りません");

	writeFileSync(source, original.replace("My first Ruvo app", "更新した日本語の見出し"));
	await expect("#2 frame drawn: linux");
	const updated = capture(window, "updated");

	assert.notEqual(updated, initial, "コードの更新が画面に出ていません");
	writeFileSync(source, original.replace("state(0);", 'state(0);\n\tconst bad: number = "x";'));
	await expect("TS2322");
	assert.notEqual(capture(window, "error"), updated, "型エラーが画面に出ていません");
	writeFileSync(source, original);
	await expect("#3 frame drawn: linux");
	assert.equal(capture(window, "recovered"), initial, "型エラーを直しても戻りません");

	xdotool("windowsize", window, "360", "600");
	await wait(SETTLE);
	assert.match(xdotool("getwindowgeometry", window), /360x600/);
	capture(window, "resized");

	xdotool("windowclose", window);
	await expect("The app exited");
} finally {
	writeFileSync(join(work, "dev.log"), log);
	server.kill();
}

console.log("Linux のウィンドウ操作を検証しました。画像と記録:", work);
