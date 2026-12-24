/**
 * Android の折りたたみの情報が、Java の配列から Rust の Viewport まで同じ位置で渡るかを
 * ソースで確かめる。
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const shell = fileURLToPath(new URL("../crates/velix-shell-android/", import.meta.url));
const observer = read("java/dev/velix/shell/FoldObserver.java");
const metrics = read("java/dev/velix/shell/WindowMetrics.java");
const bridge = read("src/bridge.rs");
const jni = read("tests/java/dev/velix/shell/JniTest.java");
const manifest = read("AndroidManifest.xml");

/** Android ホストのファイルを読む。 */
function read(path: string): string {
	return readFileSync(shell + path, "utf8");
}

assert.match(metrics, /values = new float\[16\]/, "画面の情報は 16 個");

for (const [index, name] of ["left", "top", "width()", "height()"].entries()) {
	assert(observer.includes(`values[${10 + index}] = bounds.${name};`), name);
}

assert.match(observer, /values\[14\] = halfOpened \? 2 : 1;/);
assert.match(observer, /values\[15\] = separating \? 1 : 0;/);

// Rust は 11 番目から順に読み、状態 2 を半開きとする。
const order = [
	"fold_left", "fold_top", "fold_width", "fold_height", "fold_state", "fold_separating",
];
const positions = order.map((name) => bridge.indexOf(`\t\t${name},`));

assert(positions.every((at, index) => at > 0 && (index === 0 || at > positions[index - 1])), "並び");
assert.match(bridge, /half_opened: fold_state == 2\.0/);
assert.match(manifest, /androidx\.window\.extensions/, "拡張は任意の部品として読む");

// テストから渡す配列もすべて 16 個であること。
for (const found of jni.matchAll(/resize\(id, new float\[\] \{([^}]*)\}/g)) {
	assert.equal(found[1].split(",").length, 16, found[0]);
}

console.log("Android の折りたたみ: 値の位置は一致しています");
