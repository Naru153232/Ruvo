// 仕様書 42 章の実際の TSX を Rust で変換し、イベントと更新命令を検証する。
// ネイティブの描画とヒットテストは各ホスト側のテストで扱う。
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { installMockHost } from "./mock-host.ts";
import { createLoader } from "./module-loader.mjs";

const cwd = fileURLToPath(new URL("../../..", import.meta.url));
const update = JSON.parse(execFileSync("cargo", [
	"run", "--quiet", "--locked", "-p", "velix-compiler", "--example", "dump", "--",
	"examples/counter", "src/App.tsx",
], { cwd, encoding: "utf8" }));
assert.deepEqual(update.styles.map((sheet) => sheet.id), ["src/App.css"]);
assert.match(update.styles[0].css, /--primary:\s*#2563eb/);
const host = installMockHost();
const globals = { __velix: globalThis.__velix };
createLoader(update.modules, globals)(update.entry);

/// 画面上のクラスから表示テキストを取得する。
function textOf(name) {
	return host.find((node) => node.props.class === name).children[0].text;
}

/// 操作対象のラベルを指定し、コンパイラが生成したイベントハンドラーを呼び出す。
function press(label, expected) {
	const button = host.find((node) => node.tag === "button" && node.children[0].text === label);
	const count = host.batches.length;

	host.emit(button.id, "click", { x: 12, y: 22 });
	assert.equal(textOf("counter"), String(expected));
	assert.equal(host.batches.length, count + 1);
	assert.equal(host.batches.at(-1).length, 1);
	assert.equal(host.batches.at(-1)[0][0], "setText");
}

assert.equal(textOf("title"), "Velix");
assert.equal(textOf("subtitle"), "My first Velix app");
assert.equal(textOf("counter"), "0");
press("＋", 1);
press("＋", 2);
press("−", 1);
press("リセット", 0);
press("−", -1);
const root = host.root;

for (let i = 0; i < 1000; i++) {
	const modules = update.modules.map((module) => module.id === update.entry
		? { ...module, code: module.code.replace("My first Velix app", "更新 " + i) }
		: module);

	createLoader(modules, globals)(update.entry);
	assert.equal(textOf("counter"), "-1");
	assert.equal(textOf("subtitle"), "更新 " + i);
	assert.equal(host.root, root);
}

press("リセット", 0);
press("＋", 1);
console.log("カウンターの増減、リセット、差分命令、1,000 回の再評価後の状態と操作を確認しました。");
