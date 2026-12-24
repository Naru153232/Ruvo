/**
 * Android の入力の補助について、Rust と Java の取り決めがそろっているかをソースで確かめる。
 * 出力の配列の長さと位置、自動入力の種類の番号と OS への指定の数を比べる。
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const shell = fileURLToPath(new URL("../crates/velix-shell-android/", import.meta.url));
const output = read("src/output.rs");
const native = read("java/dev/velix/shell/Native.java");
const autofill = read("java/dev/velix/shell/Autofill.java");
const keyboard = read("java/dev/velix/shell/Keyboard.java");

/** Android ホストのファイルを読む。 */
function read(path: string): string {
	return readFileSync(shell + path, "utf8");
}

/** 正規表現の最初の組を数として取り出す。 */
function number(source: string, pattern: RegExp): number {
	const found = source.match(pattern);

	assert(found, String(pattern));
	return Number(found[1]);
}

const size = number(output, /ENCODED_SIZE: usize = (\d+);/);
const encoded = output.match(/\[flags, delay, kind, start, end, from, to, hints, self\.field\]/);

assert.equal(number(native, /OUTPUT_SIZE = (\d+);/), size, "配列の長さ");
assert(encoded, "出力の並び");
assert.equal(number(native, /OUT_INPUT_HINTS = (\d+);/), 7, "入力の補助の位置");
assert.equal(number(native, /OUT_FIELD = (\d+);/), 8, "欄の番号の位置");

const fills = [...output.matchAll(/AutoFill::\w+ => (\d+),/g)].map((found) => Number(found[1]));
const first = number(autofill, /FIRST = (\d+);/);
const hintBlock = autofill.slice(autofill.indexOf("HINTS = {"), autofill.indexOf("};"));
const hints = hintBlock.split("\n").filter((line) => line.trim().startsWith("{"));

assert.deepEqual(fills, fills.map((_, index) => index + 1), "種類の番号は 1 から続く");
assert.equal(first, 2, "1 は自動入力なし");
assert.equal(hints.length, fills.length - 1, "種類ごとに OS への指定がある");

// 大文字化、自動修正、確定キーの取り出し方が encode_hints と同じであること。
assert.match(output, /fill \| enter_key << 8 \| capitalize << 12 \| autocorrect << 16/);
assert.match(keyboard, /hints >> 8 & 0xf/);
assert.match(keyboard, /hints >> 12 & 0xf/);
assert.match(keyboard, /hints >> 16 & 0xf/);
assert.match(autofill, /getLocationOnScreen/, "候補の位置は画面の座標で伝える");
console.log("Android の入力の補助: 取り決めは一致しています");
