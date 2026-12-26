/**
 * Android の文字選択について、つまみとメニューの呼び出しが Rust 側の関数とそろっているかを
 * ソースで確かめる。
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const shell = fileURLToPath(new URL("../crates/ruvo-shell-android/", import.meta.url));
const native = read("java/dev/ruvo/shell/Native.java");
const handles = read("java/dev/ruvo/shell/SelectionHandles.java");
const bridge = read("src/bridge/accessibility.rs");
const platform = read("src/platform.rs");
const output = read("src/output.rs");

/** Android ホストのファイルを読む。 */
function read(path: string): string {
	return readFileSync(shell + path, "utf8");
}

/** Java の名前を、jni_mangle が求める Rust の名前に直す。 */
function snake(name: string): string {
	return name.replace(/[A-Z]/g, (letter) => "_" + letter.toLowerCase());
}

for (const name of ["textSelection", "holdSelection", "extendSelection", "clearSelection"]) {
	assert.match(native, new RegExp(`static native \\w+ ${name}\\(`), name);
	assert.match(bridge, new RegExp(`fn ${snake(name)}\\b`), snake(name));
}

assert.match(output, /TEXT_SELECTION: i32 = 1 << 8;/);
assert.match(native, /TEXT_SELECTION = 1 << 8;/);
assert.match(platform, /fn selects_text_by_touch[^}]*true/);
assert.match(handles, /ActionMode\.TYPE_FLOATING/);
assert.match(handles, /postOnAnimation\(this::showMenu\)/, "選択を消すタップでメニューを出さない");
assert.match(handles, /getIntrinsicHeight/, "メニューがつまみを隠さない");
assert.match(handles, /Native\.edit\(.*Native\.COPY\)/);
console.log("Android の文字選択: 呼び出しは一致しています");
