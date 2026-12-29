/**
 * Android の画面の設定(ステータスバー、向き、画面を消さない)が、SDK から Activity まで
 * 同じ値で渡るかを、代役のホストと各実装のソースで確かめる。
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const engine = read("crates/ruvo-engine/src/screen.rs");
const bridge = read("crates/ruvo-shell-android/src/bridge/callbacks.rs");
const activity = read("crates/ruvo-shell-android/java/dev/ruvo/shell/MainActivity.java");

/** リポジトリのファイルを読む。 */
function read(path: string): string {
	return readFileSync(root + path, "utf8");
}

// 設定を重ねてから外すと、SDK が有効な項目だけを screen の操作で送ること。
const sent: unknown[][] = [];

Object.assign(globalThis, { __ruvo: { commit: (ops: unknown[][]) => sent.push(...ops) } });
const { Screen } = await import("../packages/ruvo/src/device/screen.ts");
const first = Screen.apply({
	statusBarHidden: true, statusBarContent: "light", orientation: "portrait", keepAwake: true,
});
const second = Screen.apply({ statusBarContent: "dark", orientation: "landscape" });

second();
first();
assert.deepEqual(sent, [
	["screen", 0, {
		statusBarHidden: true, statusBarContent: "light", orientation: "portrait", keepAwake: true,
	}],
	["screen", 0, {
		statusBarHidden: true, statusBarContent: "dark", orientation: "landscape", keepAwake: true,
	}],
	["screen", 0, {
		statusBarHidden: true, statusBarContent: "light", orientation: "portrait", keepAwake: true,
	}],
	["screen", 0, {
		statusBarHidden: false, statusBarContent: "auto", orientation: "auto", keepAwake: false,
	}],
]);

// SDK が送る値を Engine が読み、Android の番号に直すこと。
for (const value of ["auto", "light", "dark"]) {
	assert.match(engine, new RegExp(`"${value}" => StatusBarContent::`), value);
}

for (const value of ["auto", "portrait", "landscape"]) {
	assert.match(engine, new RegExp(`"${value}" => ScreenOrientation::`), value);
}

assert.match(bridge, /ScreenOrientation::Portrait => 1/);
assert.match(bridge, /ScreenOrientation::Landscape => 2/);
assert.match(bridge, /StatusBarContent::Light => 1/);
assert.match(bridge, /StatusBarContent::Dark => 2/);

// Activity が番号を OS の指定に直すこと。
const request = "setRequestedOrientation\\(ActivityInfo\\.SCREEN_ORIENTATION_USER_";

assert.match(activity, new RegExp(`case 1:\\s+${request}PORTRAIT\\)`));
assert.match(activity, new RegExp(`case 2:\\s+${request}LANDSCAPE\\)`));
assert.match(activity, /FLAG_KEEP_SCREEN_ON/);
assert.match(activity, /BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE/);
console.log("Android の画面の設定: 値の受け渡しは一致しています");
