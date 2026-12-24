/**
 * 生成済みの Web カウンターを検査する。開発用通信や動的な更新の入口を残さない。
 */
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import assert from "node:assert/strict";

const dir = process.argv[2];

assert(dir, "引数に Web のビルド先を指定してください");

const names = readdirSync(dir);

const required = [
	"index.html", "main.js", "resources.json", "application.js", "velix-shell-web.wasm",
];

for (const name of required) {
	assert(names.includes(name), name);
}

for (const unused of ["settings.js", "connection.js", "development.js", "dev.json"]) {
	assert(!names.includes(unused), unused);
}

for (const name of names.filter((file) => file.endsWith(".js"))) {
	const js = readFileSync(join(dir, name), "utf8");

	assert.doesNotMatch(
		js,
		/\b(?:WebSocket|collectStale|moduleScopes)\b|\beval\s*\(|__velix\/dev\.json|VELIX_TOKEN/,
		name,
	);

	for (const [, file] of js.matchAll(/(?:from\s+|import\()["']\.\/([^"']+)["']/g)) {
		assert(names.includes(file), name + " が読み込む " + file + " がありません");
	}
}

const resources = JSON.parse(readFileSync(join(dir, "resources.json"), "utf8"));

assert(Array.isArray(resources.styles) && resources.styles.length > 0);
assert(Array.isArray(resources.assets));

const binary = readFileSync(join(dir, "velix-shell-web.wasm"));

for (const identifier of ["moduleScopes", "developmentModules", "collectStale", "VELIX_TOKEN"]) {
	assert(!binary.includes(identifier), identifier);
}

const wasm = new WebAssembly.Module(binary);
const imports = WebAssembly.Module.imports(wasm).map((item) => item.name);
const exports = WebAssembly.Module.exports(wasm).map((item) => item.name);

assert(!imports.includes("send") && !imports.includes("js_eval"));
assert(!exports.includes("velix_connected") && !exports.includes("velix_message"));
console.log("Web の同梱版を検証しました", names.length, "ファイル");
