/**
 * Windows の操作部品とダイアログを、Linux の Wine で操作して検査する。
 *
 * 引数に `ruvo` の実行ファイルと、`x86_64-pc-windows-gnu` 向けの `ruvo-shell-windows.exe` を指定する。
 *
 * - 部品を並べた一時アプリを、開発サーバーと Windows のホストで開く。`ruvo dev windows` は Windows
 *   でしか使えないので、Linux 用のホストを作る cargo を、Wine で開くものに置き換える
 * - 押す、引く、入力する操作の結果を、アプリが出す記録で確かめる。画像は目で確認できるように残す
 * - 設定と Wine の環境は一時フォルダーに作り、使っている環境を変えない
 * - X11 の画面 (`DISPLAY`)、ウィンドウマネージャー、Wine、xdotool、ImageMagick (`import`) が必要。
 *   画面がなければ `xvfb-run` の中で、ウィンドウマネージャーを起動してから実行する
 */
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as wait } from "node:timers/promises";

/** Wine の環境の準備を含めて、最初の画面を待つ上限（ミリ秒）。 */
const START_TIMEOUT = 180000;
/** 操作の結果か、ダイアログの表示を待つ上限（ミリ秒）。 */
const STEP_TIMEOUT = 15000;

/** 部品を決まった位置に置き、変化を記録に出すアプリ。 */
const APP = `
import {
	ActionSheet, Checkbox, ComboBox, DatePicker, Radio, Slider, Stepper,
	alertDialog, confirmDialog, promptDialog, useState,
} from "ruvo";

const say = (text: string) => console.log("[" + text + "]");

const at = (top: number) => ({ position: "absolute", left: "20px", top: top + "px" });

export default function App() {
	const [checked, setChecked] = useState(false);
	const [picked, setPicked] = useState(false);
	const [level, setLevel] = useState(0);
	const [count, setCount] = useState(1);
	const [date, setDate] = useState("2026-12-27");
	const [text, setText] = useState("");
	const [choice, setChoice] = useState("");

	return (
		<view style={{ height: "100%" }}>
			<view style={at(20)}>
				<Checkbox checked={checked} onChange={(value) => { setChecked(value); say("check " + value); }} />
			</view>
			<view style={at(60)}>
				<Radio checked={picked} onChange={() => { setPicked(true); say("radio"); }} />
			</view>
			<view style={at(100)}>
				<Slider value={level} min={0} max={100} step={50} style={{ width: "200px" }}
					onChange={(value) => { setLevel(value); say("slide " + value); }} />
			</view>
			<view style={at(140)}>
				<Stepper value={count} onChange={(value) => { setCount(value); say("step " + value); }} />
			</view>
			<view style={at(200)}>
				<button style={{ width: "100px", height: "30px" }}
					onPress={() => alertDialog({ title: "A" }).then(() => say("alert"))}>Alert</button>
			</view>
			<view style={at(240)}>
				<button style={{ width: "100px", height: "30px" }}
					onPress={() => confirmDialog({ title: "C" }).then((value) => say("confirm " + value))}>Confirm</button>
			</view>
			<view style={at(280)}>
				<button style={{ width: "100px", height: "30px" }}
					onPress={() => promptDialog({ title: "P" }).then((value) => say("prompt " + value))}>Prompt</button>
			</view>
			<view style={at(320)}>
				<button style={{ width: "100px", height: "30px" }}
					onPress={() => ActionSheet.show({ title: "S", actions: [{ label: "One" }, { label: "Two" }] })
						.then((value) => say("sheet " + value))}>Sheet</button>
			</view>
			<view style={at(360)}>
				<DatePicker value={date} style={{ width: "130px", height: "30px" }}
					onChange={(value) => { setDate(value); say("date " + value); }} />
			</view>
			<view style={{ position: "absolute", left: "400px", top: "20px" }}>
				<input value={text} style={{ width: "160px", height: "30px" }}
					onFocus={() => say("input focus")} onBlur={() => say("input blur")}
					onChangeText={(value) => { setText(value); say("input " + value); }} />
			</view>
			<view style={{ position: "absolute", left: "400px", top: "80px" }}>
				<ComboBox value={choice} options={["one", "two"]} style={{ width: "160px" }}
					onChange={(value) => { setChoice(value); say("combo " + value); }} />
			</view>
			<view style={{ position: "absolute", left: "400px", top: "140px" }}>
				<input style={{ width: "160px", height: "30px" }} onFocus={() => say("next focus")} />
			</view>
		</view>
	);
}
`;

/** 部品の新しい版 (comctl32 v6) を使うための宣言。MSVC 以外では実行ファイルに入らない。 */
const MANIFEST = `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0"><dependency><dependentAssembly>
<assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0"
processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
</dependentAssembly></dependency></assembly>
`;

assert.equal(process.platform, "linux", "Linux で実行してください");
assert(process.env.DISPLAY, "X11 の DISPLAY が必要です");
const [cli, host] = process.argv.slice(2);

assert(cli && host, "引数に ruvo と ruvo-shell-windows.exe を指定してください");

const work = mkdtempSync(join(tmpdir(), "ruvo-windows-controls-"));
const app = join(work, "app");
const tools = join(work, "tools");
const runtime = join(work, "runtime");
const program = join(work, "ruvo-shell-windows.exe");

for (const folder of [join(app, "src"), join(work, "node_modules"), join(work, "home"), tools]) {
	mkdirSync(folder, { recursive: true });
}

mkdirSync(runtime, { mode: 0o700 });
copyFileSync("examples/counter/tsconfig.json", join(app, "tsconfig.json"));
symlinkSync(resolve("packages/ruvo"), join(work, "node_modules/ruvo"));
writeFileSync(join(app, "src/App.tsx"), APP);
copyFileSync(host, program);
writeFileSync(program + ".manifest", MANIFEST);
writeFileSync(join(tools, "host"), `#!/bin/sh\nexec wine "${program}"\n`, { mode: 0o755 });
writeFileSync(join(tools, "cargo"), `#!/bin/sh
out="\${CARGO_TARGET_DIR:-target}"
target=""
while [ $# -gt 0 ]; do
	case "$1" in
		--target-dir) out="$2" ;;
		--target) target="$2" ;;
	esac
	shift
done
mkdir -p "$out/$target/release"
cp "${join(tools, "host")}" "$out/$target/release/ruvo-shell-linux"
`, { mode: 0o755 });

const env = {
	...process.env,
	HOME: join(work, "home"),
	PATH: tools + ":" + process.env.PATH,
	RUVO_SOURCE: resolve("."),
	WINEDEBUG: "-all",
	WINEPREFIX: join(work, "wine"),
	XDG_RUNTIME_DIR: runtime,
};
const server = spawn(resolve(cli), ["dev", "linux", "--root", app, "-y"], {
	env, stdio: ["ignore", "pipe", "pipe"],
});
let log = "";
/** 記録のうち、確かめ終えた位置。同じ文を前の操作の結果と取り違えない。 */
let read = 0;

for (const stream of [server.stdout, server.stderr]) {
	stream.setEncoding("utf8").on("data", (text: string) => {
		log += text;
	});
}

/** 記録に `text` が新しく現れるまで待つ。 */
async function expect(text: string, timeout = STEP_TIMEOUT): Promise<void> {
	const until = Date.now() + timeout;

	while (!log.includes(text, read)) {
		assert(Date.now() < until && server.exitCode === null, text + " がありません\n" + log);
		await wait(50);
	}

	read = log.indexOf(text, read) + text.length;
}

/** xdotool を実行し、出力を返す。 */
function xdotool(...args: string[]): string {
	return execFileSync("xdotool", args, { encoding: "utf8" }).trim();
}

/** 今あるウィンドウの番号を返す。一つもなければ空にする。 */
function windows(): string[] {
	try {
		return xdotool("search", "--onlyvisible", "--name", "^Ruvo$").split("\n").filter(Boolean);
	} catch {
		return [];
	}
}

/** 画面全体を撮って残す。 */
function capture(name: string): void {
	execFileSync("import", ["-window", "root", join(work, name + ".png")]);
}

try {
	await expect("frame drawn: windows", START_TIMEOUT);
	await wait(1000);
	const window = windows()[0]!;

	/** ウィンドウの左上から数えた位置を押す。 */
	const click = (x: number, y: number) => {
		xdotool("mousemove", "--window", window, String(x), String(y), "click", "1");
	};

	/** 開くボタンを押し、ダイアログが前面に出てからキーを送る。 */
	const answer = async (y: number, name: string, ...keys: string[]) => {
		const until = Date.now() + STEP_TIMEOUT;

		click(70, y);

		while (windows().length < 2) {
			assert(Date.now() < until, name + " が別のウィンドウで開きません");
			await wait(50);
		}

		await wait(500);
		capture(name);

		if (keys.length > 0) {
			xdotool("key", ...keys);
		}
	};

	capture("start");
	click(28, 28);
	await expect("[check true]");
	click(28, 68);
	await expect("[radio]");
	xdotool("mousemove", "--window", window, "30", "110", "mousedown", "1");
	xdotool("mousemove", "--window", window, "80", "110", "sleep", "0.1");
	xdotool("mousemove", "--window", window, "215", "110", "sleep", "0.1", "mouseup", "1");
	await expect("[slide 100]");
	click(58, 152);
	await expect("[step 2]");

	await answer(215, "alert", "Return");
	await expect("[alert]");
	await answer(255, "confirm-cancel", "Escape");
	await expect("[confirm false]");
	await answer(255, "confirm", "Return");
	await expect("[confirm true]");
	await answer(295, "prompt", "a", "b", "Return");
	await expect("[prompt ab]");
	await answer(335, "sheet", "Return");
	await expect("[sheet 0]");
	// Wine の暦は矢印キーに対応しないので、28 日の升を押す。
	await answer(375, "date");
	const calendar = windows().find((other) => other !== window)!;

	xdotool("mousemove", "--window", calendar, "50", "122", "click", "1", "key", "Return");
	await expect("[date 2026-12-28]");

	// OS の入力欄の編集を始めると Ruvo の欄のフォーカスが外れ、Ruvo の欄を押すと戻る。
	click(480, 35);
	await expect("[input focus]");
	xdotool("key", "a");
	await expect("[input a]");
	click(460, 93);
	await expect("[input blur]");
	xdotool("key", "b");
	await expect("[combo b]");
	click(480, 35);
	await expect("[input focus]");
	xdotool("key", "End", "c");
	await expect("[input ac]");

	// OS の欄から Tab で出ると、最初の要素ではなく、次にある Ruvo の欄へ移る。
	click(460, 93);
	await expect("[input blur]");
	xdotool("key", "Tab");
	await expect("[next focus]");
	capture("end");
} finally {
	writeFileSync(join(work, "dev.log"), log);
	server.kill();

	try {
		execFileSync("wineserver", ["-k"], { env });
	} catch {
		// もう終わっている。
	}
}

console.log("Windows の操作部品とダイアログを検証しました。画像と記録:", work);
