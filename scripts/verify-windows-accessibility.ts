/**
 * Windows の同梱版が、読み上げの要素を UI Automation で公開しているかを検査する。まだ一度も実行していない。
 *
 * `velix build windows` の出力先を引数に取る。アプリを起動し、PowerShell の UI Automation クライアントで
 * ウィンドウの中の要素を読み、名前の付いた要素があることを確かめる。読み上げの内容は人が確認する。
 *
 * データは一時フォルダに保存し、利用者の保存先には触れない。
 */
import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as wait } from "node:timers/promises";

/** 実行ファイルの名前。CLI の `platform/desktop.rs` が決める。 */
const EXECUTABLE = "Velix.exe";
/** 最初の画面が出るまで待つ時間（ミリ秒）。 */
const OPEN_TIME = 5000;

/** プロセスのウィンドウから、名前の付いた要素を「種類<TAB>名前」の行で書き出す PowerShell。 */
const READ_ELEMENTS = `
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$process = Get-Process -Id $env:VELIX_PROCESS
$root = [System.Windows.Automation.AutomationElement]::FromHandle($process.MainWindowHandle)
$all = $root.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
foreach ($element in $all) {
	$name = $element.Current.Name
	if ($name) { "$($element.Current.ControlType.ProgrammaticName)\`t$name" }
}
`;

const [folder] = process.argv.slice(2);

assert.equal(process.platform, "win32", "Windows で実行してください");
assert(folder, "引数に Windows のビルド先を指定してください");

/** アプリを動かしたまま、UI Automation で要素を読む。 */
async function readElements(executable: string, temporary: string): Promise<string[]> {
	const app = spawn(executable, {
		env: { ...process.env, LOCALAPPDATA: temporary },
		stdio: "ignore",
	});

	try {
		await wait(OPEN_TIME);
		assert(app.pid !== undefined && app.exitCode === null, "すぐに終わりました");

		const result = spawnSync("powershell", ["-NoProfile", "-Command", READ_ELEMENTS], {
			encoding: "utf8",
			env: { ...process.env, VELIX_PROCESS: String(app.pid) },
			timeout: 30000,
		});

		assert.equal(result.status, 0, result.stderr);
		return result.stdout.split(/\r?\n/).filter((line) => line.length > 0);
	} finally {
		app.kill();
	}
}

const temporary = mkdtempSync(join(tmpdir(), "velix-windows-accessibility-"));

try {
	const elements = await readElements(join(resolve(folder), EXECUTABLE), temporary);

	assert(elements.length > 0, "名前の付いた要素がありません");
	console.log(elements.join("\n"));
} finally {
	rmSync(temporary, { recursive: true, force: true });
}

console.log("Windows の読み上げの要素を確認しました");
