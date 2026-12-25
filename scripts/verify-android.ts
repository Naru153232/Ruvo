/**
 * Android 仮想端末上で同梱版を操作する統合テスト。
 * 検査専用の識別子を作り、前面のアプリが一致するときだけ入力する。
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { buildSample } from "./mobile/build.ts";
import { verifyInput } from "./mobile/android.ts";
import { setTimeout as delay } from "node:timers/promises";

const serial = process.argv[2];
const runId = "v" + process.pid + Date.now();
const activity = "dev.ruvo.shell.MainActivity";

assert(/^emulator-\d+$/.test(serial), "検査専用のエミュレーターを指定してください");

/** UI Automator の 1 要素の属性。 */
type Item = Record<string, string>;
/** 画面に対する操作と確認。 */
type Screen = ReturnType<typeof screen>;

/** 接続先を固定し、エミュレーターの応答を受け取る。 */
function adb(...args: string[]): string {
	return execFileSync(process.env.ADB ?? "adb", ["-s", serial, ...args], {
		encoding: "utf8", timeout: 30000, stdio: ["ignore", "pipe", "pipe"],
	});
}

/** 検査対象が前面にあるかを確かめる。他のアプリの情報は記録しない。 */
function foreground(id: string): void {
	const focus = adb("shell", "dumpsys", "window", "displays")
		.split("\n").find((line) => line.includes("mCurrentFocus="));

	assert(focus?.includes(id + "/" + activity), "検査対象が前面にありません " + id);
}

/** UI Automator で検査対象の可視要素だけを取得する。 */
function readScreen(id: string): Item[] {
	foreground(id);

	const xml = adb("exec-out", "uiautomator", "dump", "/dev/tty");
	const result: Item[] = [];

	for (const [tag] of xml.matchAll(/<node [^>]+>/g)) {
		const item = Object.fromEntries(Array.from(tag.matchAll(/ ([\w-]+)="([^"]*)"/g),
			([, name, value]) => [name, value]));

		if (item.package === id) {
			result.push(item);
		}
	}

	assert(result.length, "画面の情報が取得できません " + id);
	return result;
}

/** 画面の内容を取得し直し、現在の要素から座標を求める。 */
function screen(id: string) {
	let items: Item[] = [];

	/** レイアウトの更新を待ち、必要なテキストが現れたことを確認する。 */
	async function expect(...labels: string[]): Promise<void> {
		await delay(350);

		for (let i = 0; i < 3; i++) {
			items = readScreen(id);

			if (labels.every((label) => items.some((item) => item.text === label))) {
				return;
			}
		}

		assert.fail("表示を確認できません " + labels.join("、"));
	}

	/** 直前に読んだ操作可能なボタンまたは入力欄を 1 件だけ押す。 */
	function tap(label?: string): void {
		const target = label === undefined
			? items.filter((item) => item.class === "android.widget.EditText")
			: items.filter((item) => item.text === label && item.class === "android.widget.Button");

		assert.equal(target.length, 1, label ?? "入力欄");

		const [node] = target;

		assert.equal(node.enabled, "true");

		const [x, y, right, bottom] = node.bounds.match(/-?\d+/g)!.map(Number);

		assert(x >= 0 && y >= 0 && right > x && bottom > y);
		input("tap", Math.floor((x + right) / 2), Math.floor((y + bottom) / 2));
	}

	/** 端末操作の直前にもパッケージを照合する。 */
	function input(...args: (string | number)[]): void {
		foreground(id);
		adb("shell", "input", ...args.map(String));
	}

	/** 操作後の値に加え、無効なボタンの情報も検査できるようにする。 */
	function disabled(label: string): void {
		assert(items.some((node) => node.text === label && node.enabled === "false"), label);
	}

	/** 実際に描画した SurfaceView の境界を調べる。 */
	function bounds(): number[] {
		const item = items.find((node) => node.class === "android.view.SurfaceView");

		assert(item);
		return item.bounds.match(/-?\d+/g)!.map(Number);
	}

	/** 端末の縦横を返す。 */
	function landscape(): boolean {
		const [x, y, right, bottom] = bounds();

		return right - x > bottom - y;
	}

	/** 見出しや記録の表示を避け、画面中央の星を操作する。 */
	function center(): void {
		const [x, y, right, bottom] = bounds();

		input("tap", Math.floor((x + right) / 2), Math.floor((y + bottom) / 2));
	}

	return { expect, tap, input, disabled, landscape, center };
}

/** 検査アプリをインストールせずに再度前面へ戻す。 */
async function launch(id: string): Promise<void> {
	const result = adb("shell", "am", "start", "-W", "-n", id + "/" + activity);

	assert.match(result, /^Status: ok\s*$/m);
	await delay(500);
	foreground(id);
}

/** サンプルごとの操作と確認の手順。 */
type Exercise = (ui: Screen, id: string) => Promise<void>;

/** インストールに成功した今回のアプリだけを検査終了時に削除する。 */
async function verify(root: string, name: string, exercise: Exercise): Promise<void> {
	const id = "dev.ruvo.verify." + runId + "." + name;

	console.log("検査開始", id);

	const apk = buildSample(root, "android", name, id);

	assert.equal(adb("shell", "pm", "list", "packages", id).trim(), "");
	assert.match(adb("install", apk), /Success/);

	try {
		await launch(id);
		await exercise(screen(id), id);

		if (["input", "touch", "notifications", "denied", "camera", "location"].includes(name)) {
			verifyInput(root, id, adb);
		}

		console.log("成功", name);
	} finally {
		assert.match(adb("uninstall", id), /Success/);
	}
}

/** 増減、背面からの復帰、リセットまでを同じプロセスで行う。 */
async function counter({ expect, tap, input, landscape }: Screen, id: string): Promise<void> {
	await expect("0", "＋", "−", "リセット");
	tap("＋");
	await expect("1");

	if (process.env.RUVO_TEST_ROTATE === "1") {
		await rotate(id, expect, tap, landscape);
	} else {
		tap("＋");
		await expect("2");
	}

	input("keyevent", "KEYCODE_HOME");
	await delay(750);
	await launch(id);
	await expect("2");
	tap("−");
	await expect("1");
	tap("リセット");
	await expect("0");
}

/** 向きの固定設定を変えず、エミュレーターを回して元の向きへ戻す。 */
async function rotate(
	id: string,
	expect: Screen["expect"],
	tap: Screen["tap"],
	landscape: Screen["landscape"],
): Promise<void> {
	assert.equal(adb("shell", "cmd", "window", "user-rotation").trim(), "free");

	const before = landscape();

	foreground(id);
	assert.match(adb("emu", "rotate"), /OK/);

	try {
		await delay(1400);
		await expect("1");
		assert.notEqual(landscape(), before, "回転後に画面の縦横が変化しません");
		tap("＋");
		await expect("2");
	} finally {
		for (let i = 0; i < 3; ++i) {
			assert.match(adb("emu", "rotate"), /OK/);
			await delay(900);
		}
	}

	await expect("2");
	assert.equal(landscape(), before);
	console.log("回転中の操作と表示の復元を確認しました");
}

/** フォーカス、英数字の入力と消去を確認する。 */
async function edit({ expect, disabled, tap, input }: Screen): Promise<void> {
	await expect("こんにちは", "入力を消す");
	disabled("入力を消す");
	tap();
	await delay(700);
	input("text", "Sora72");
	await expect("Sora72", "こんにちは、Sora72");
	tap("入力を消す");
	await expect("こんにちは");
	disabled("入力を消す");
}

/** 画面中央を一本の指で押し、指を離した後の記録を消す。 */
async function touch({ expect, tap, disabled, center }: Screen): Promise<void> {
	await expect("最大 0 点", "接触中 0 点");
	disabled("リセット");
	center();
	await expect("最大 1 点", "接触中 0 点");
	tap("リセット");
	await expect("最大 0 点");
}

/** 「戻る」でモーダル、詳細画面の順に閉じて本棚を復元する。 */
async function navigate(
	{ expect, tap, input }: Pick<Screen, "expect" | "tap" | "input">,
	id: string,
): Promise<void> {
	await expect("波の手紙");
	tap("波の手紙");
	await expect("メモを書く");
	tap("メモを書く");
	await expect("メモを編集");
	input("keyevent", "KEYCODE_BACK");
	await expect("メモを書く");
	input("keyevent", "KEYCODE_BACK");
	await expect("読書ノート", "本棚");
	await notes({ expect, tap, input }, id);
}

/** メモを書いて再起動し、画面とメモの復元、削除の取り消し、削除後の再起動まで調べる。 */
async function notes(
	{ expect, tap, input }: Pick<Screen, "expect" | "tap" | "input">,
	id: string,
): Promise<void> {
	tap("波の手紙");
	await expect("メモを書く");
	tap("メモを書く");
	await expect("メモを編集", "この端末のアプリ内に保存します。");
	tap();
	await delay(700);
	input("text", "Sea82");
	await expect("Sea82", "保存する");
	tap("保存する");
	await expect("Sea82", "メモを修正");
	adb("shell", "am", "force-stop", id);
	await launch(id);
	// 画面履歴も保存されるので、再起動後は読んでいた本に戻る。
	await expect("Sea82", "メモを修正");
	input("keyevent", "KEYCODE_BACK");
	await expect("メモ", "読書ノート");
	tap("メモ");
	await expect("波の手紙");
	tap("波の手紙");
	await expect("Sea82", "メモを修正");
	tap("メモを修正");
	await expect("メモを削除");
	tap("メモを削除");
	await expect("削除する", "編集に戻る");
	tap("編集に戻る");
	await expect("Sea82", "メモを削除");
	tap("メモを削除");
	await expect("削除する");
	tap("削除する");
	await expect("メモを書く", "メモはまだありません。");
	adb("shell", "am", "force-stop", id);
	await launch(id);
	await expect("メモを書く", "メモはまだありません。");
	input("keyevent", "KEYCODE_BACK");
	await expect("本を開いて、最初のメモを書きましょう。");
}

/** 端末で設定を保存し、プロセスを作り直しても読み出せることを確認する。 */
async function preferences({ expect, tap }: Screen, id: string): Promise<void> {
	await expect("ダーク");
	tap("ダーク");
	await expect("ダーク表示", "設定を保存しました");
	adb("shell", "am", "force-stop", id);
	await launch(id);
	await expect("ダーク表示", "前回の設定を読み込みました");
	tap("初期設定に戻す");
	await expect("初期設定に戻しました");
}

/** 許可画面が起動時には出ないことを確認する。OS の決定と投稿は専用の検査 APK で扱う。 */
async function notifications({ expect, tap }: Screen): Promise<void> {
	const modern = Number(adb("shell", "getprop", "ro.build.version.sdk").trim()) >= 33;
	const state = modern ? "未設定" : "オン";

	await expect("お茶の時間", state, "設定を再確認");
	tap("設定を再確認");
	await expect(state, modern ? "通知の許可を求める" : "通知を送る");
}

/** 起動時は測位せず、対応 SDK の場合だけ確認ボタンを表示する。 */
async function location({ expect }: Screen): Promise<void> {
	const modern = Number(adb("shell", "getprop", "ro.build.version.sdk").trim()) >= 30;

	await expect("いまの座標", modern ? "現在地を確認" : "この環境では利用できません");
}

/** 起動時に撮影しないことだけを確かめる。ボタン操作は代役を登録した検査に限る。 */
async function camera({ expect }: Screen): Promise<void> {
	await expect("旅の一枚", "夕暮れの岬", "写真を撮る");
}

/** 選色を確認する。端末のクリップボードは変更しない。 */
async function colors({ expect, tap, disabled }: Screen): Promise<void> {
	await expect("#214E69", "茜色");
	tap("茜色");
	await expect("#AC3546", "あかねいろ", "茜色、選択中");
	disabled("茜色、選択中");
}

assert.equal(adb("shell", "getprop", "ro.kernel.qemu").trim(), "1", "仮想端末を確認できません");

const tests: Record<string, Exercise> = {
	counter, input: edit, touch, navigation: navigate, preferences, device: colors,
	notifications, denied: notifications, camera, location,
};
const names = process.argv.length > 3 ? process.argv.slice(3) : Object.keys(tests);

assert(names.every((name) => Object.hasOwn(tests, name)), "サンプルの名前を確認してください");

const root = mkdtempSync(join(tmpdir(), "ruvo-android-"));

try {
	for (const name of new Set(names)) {
		await verify(root, name, tests[name]);
	}
} finally {
	rmSync(root, { recursive: true, force: true });
}
