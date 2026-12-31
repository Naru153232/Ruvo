/**
 * AI 向けの早見表が、SDK の公開している名前と読み込み先に追いついているかを調べる。
 */
import { readFileSync } from "node:fs";

/** リポジトリのルートからファイルを読む。 */
function read(path: string): string {
	return readFileSync(new URL(`../${path}`, import.meta.url), "utf8");
}

const guide = read("docs/ai-guide.md");
const manifest = JSON.parse(read("packages/ruvo/package.json")) as { exports: Record<string, string> };
const source = read("packages/ruvo/src/index.ts") + read("packages/ruvo/src/core/core.ts");
const names: string[] = [];
const failures: string[] = [];

// 型を除く再公開と、core.ts で定義する部品の名前を集める。
for (const [, list] of source.matchAll(/^export \{([^}]*)\}/gm)) {
	names.push(...list.split(",").map((name) => name.trim()).filter((name) => name && !name.startsWith("type ")));
}

for (const [, name] of source.matchAll(/^export const (\w+)/gm)) {
	names.push(name);
}

// アプリが直接呼ばない名前は載せない。
const internal = new Set(["__ruvoStart", "createElement", "Fragment", "render", "getViewport", "onAppEvent", "systemLocale"]);

for (const name of names) {
	if (!internal.has(name) && !new RegExp(`\`${name}\\b`).test(guide)) {
		failures.push(`早見表にない名前: ${name}`);
	}
}

// ruvo/env はアプリごとに CLI が型を生成し、コンパイラが定数に置き換える仮想モジュール。
for (const [, path] of guide.matchAll(/`ruvo\/([a-z-]+)`/g)) {
	if (path !== "env" && !(`./${path}` in manifest.exports)) {
		failures.push(`公開していない読み込み先: ruvo/${path}`);
	}
}

if (failures.length) {
	throw new Error(failures.join("\n"));
}

console.log(`公開している ${names.length} 件の名前と読み込み先を確認しました`);
