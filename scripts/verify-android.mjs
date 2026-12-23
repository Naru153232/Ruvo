/**
 * Android 仮想端末上で同梱版を操作する統合テスト。
 * 検査専用の識別子を作り、前面のアプリが一致するときだけ入力する。
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { buildSample } from "./mobile/build.mjs";
import { setTimeout as delay } from "node:timers/promises";

const serial = process.argv[2];
const runId = "v" + process.pid + Date.now();
const activity = "dev.velix.shell.MainActivity";

assert(/^emulator-\d+$/.test(serial), "検査専用のエミュレーターを指定してください");

/** 接続先を固定し、エミュレーターの応答を受け取る。 */
function adb(...args) {
	return execFileSync(process.env.ADB ?? "adb", ["-s", serial, ...args], {
		encoding: "utf8", timeout: 30000, stdio: ["ignore", "pipe", "pipe"],
	});
}

/** 検査対象が前面にあるかを確かめる。他のアプリの情報は記録しない。 */
function foreground(id) {
	const focus = adb("shell", "dumpsys", "window", "displays")
		.split("\n").find((line) => line.includes("mCurrentFocus="));
	assert(focus?.includes(id + "/" + activity), "検査対象が前面にありません " + id);
}

/** UI Automator で検査対象の可視要素だけを取得する。 */
function readScreen(id) {
	foreground(id);
	const xml = adb("exec-out", "uiautomator", "dump", "/dev/tty");
	const result = [];
	for (const [tag] of xml.matchAll(/<node [^>]+>/g)) {
		const item = Object.fromEntries(Array.from(tag.matchAll(/ ([\w-]+)="([^"]*)"/g),
			([, name, value]) => [name, value]));
		if (item.package === id) result.push(item);
	}
	assert(result.length, "画面の情報が取得できません " + id);
	return result;
}

/** 画面の内容を取得し直し、現在の要素から座標を求める。 */
function screen(id) {
	let items = [];
	/** レイアウトの更新を待ち、必要なテキストが現れたことを確認する。 */
	async function expect(...labels) {
		await delay(350);
		for (let i = 0; i < 3; i++) {
			items = readScreen(id);
			if (labels.every((label) => items.some((item) => item.text === label))) return;
		}
		assert.fail("表示を確認できません " + labels.join("、"));
	}

	/** 直前に読んだ操作可能なボタンまたは入力欄を 1 件だけ押す。 */
	function tap(label) {
		const target = label === undefined
			? items.filter((item) => item.class === "android.widget.EditText")
			: items.filter((item) => item.text === label && item.class === "android.widget.Button");
		assert.equal(target.length, 1, label ?? "入力欄");
		const [node] = target;
		assert.equal(node.enabled, "true");
		const [x, y, right, bottom] = node.bounds.match(/-?\d+/g).map(Number);
		assert(x >= 0 && y >= 0 && right > x && bottom > y);
		input("tap", Math.floor((x + right) / 2), Math.floor((y + bottom) / 2));
	}

	/** 端末操作の直前にもパッケージを照合する。 */
	function input(...args) {
		foreground(id);
		adb("shell", "input", ...args.map(String));
	}

	/** 操作後の値に加え、無効なボタンの情報も検査できるようにする。 */
	function disabled(label) {
		assert(items.some((node) => node.text === label && node.enabled === "false"), label);
	}
	/** 実際に描画した SurfaceView の境界から縦横を区別する。 */
	function landscape() {
		const item = items.find((node) => node.class === "android.view.SurfaceView");
		assert(item);
		const [x, y, right, bottom] = item.bounds.match(/-?\d+/g).map(Number);
		return right - x > bottom - y;
	}
	return { expect, tap, input, disabled, landscape };
}

/** 検査アプリをインストールせずに再度前面へ戻す。 */
async function launch(id) {
	const result = adb("shell", "am", "start", "-W", "-n", id + "/" + activity);
	assert.match(result, /^Status: ok\s*$/m);
	await delay(500);
	foreground(id);
}

/** インストールに成功した今回のアプリだけを検査終了時に削除する。 */
async function verify(root, name, exercise) {
	const id = "dev.velix.verify." + runId + "." + name;
	console.log("検査開始", id);
	const apk = buildSample(root, "android", name, id);
	assert.equal(adb("shell", "pm", "list", "packages", id).trim(), "");
	assert.match(adb("install", apk), /Success/);
	try {
		await launch(id);
		await exercise(screen(id), id);
		console.log("成功", name);
	} finally {
		assert.match(adb("uninstall", id), /Success/);
	}
}

/** 増減、背面からの復帰、リセットまでを同じプロセスで行う。 */
async function counter({ expect, tap, input, landscape }, id) {
	await expect("0", "＋", "−", "リセット");
	tap("＋");
	await expect("1");
	if (process.env.VELIX_TEST_ROTATE === "1") {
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
async function rotate(id, expect, tap, landscape) {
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
async function edit({ expect, disabled, tap, input }) {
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

/** 「戻る」でモーダル、詳細画面の順に閉じて本棚を復元する。 */
async function navigate({ expect, tap, input }) {
	await expect("波の手紙");
	tap("波の手紙");
	await expect("メモを書く");
	tap("メモを書く");
	await expect("メモを編集");
	input("keyevent", "KEYCODE_BACK");
	await expect("メモを書く");
	input("keyevent", "KEYCODE_BACK");
	await expect("読書ノート", "本棚");
}

/** 端末で設定を保存し、プロセスを作り直しても読み出せることを確認する。 */
async function preferences({ expect, tap }, id) {
	await expect("ダーク");
	tap("ダーク");
	await expect("ダーク表示", "設定を保存しました");
	adb("shell", "am", "force-stop", id);
	await launch(id);
	await expect("ダーク表示", "前回の設定を読み込みました");
	tap("初期設定に戻す");
	await expect("初期設定に戻しました");
}

/** 選色を確認する。端末のクリップボードは変更しない。 */
async function colors({ expect, tap, disabled }) {
	await expect("#214E69", "茜色");
	tap("茜色");
	await expect("#AC3546", "あかねいろ", "茜色、選択中");
	disabled("茜色、選択中");
}

assert.equal(adb("shell", "getprop", "ro.kernel.qemu").trim(), "1", "仮想端末を確認できません");
const tests = { counter, input: edit, navigation: navigate, preferences, device: colors };
const names = process.argv.length > 3 ? process.argv.slice(3) : Object.keys(tests);
assert(names.every((name) => Object.hasOwn(tests, name)), "サンプルの名前を確認してください");
const root = mkdtempSync(join(tmpdir(), "velix-android-"));
try {
	for (const name of new Set(names)) await verify(root, name, tests[name]);
} finally {
	rmSync(root, { recursive: true, force: true });
}
