// examples/hello を compiler にかけ、代役のホストとローダーで実行する。
// 実行: node --experimental-strip-types test/run-example.mjs

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { createLoader } from "./module-loader.mjs";
import { installMockHost } from "./mock-host.ts";

const repo = fileURLToPath(new URL("../../..", import.meta.url));
// `root` を velix-compiler にかけて update を受け取る。
function compile(root) {
	const args = ["run", "-q", "-p", "velix-compiler", "--example", "dump", "--", root];

	return JSON.parse(execFileSync("cargo", args, { cwd: repo, encoding: "utf8" }));
}

const update = compile("examples/hello");

const host = installMockHost();
globalThis.__velix.viewport = { width: 390, height: 844, safeArea: { top: 47, bottom: 34 } };
// 言語の組み込みだけの context。Node や DOM の API はない。
createLoader(update.modules, { __velix: globalThis.__velix })(update.entry);

const button = host.find((n) => n.tag === "button");
host.emit(button.id, "click", { x: 1, y: 1 });
console.log(host.dump());
assert.match(host.dump(), /"390"" × ""844"/);
assert.match(host.dump(), /"Count: ""1"/);
assert.deepEqual(
	update.styles.map((s) => s.id),
	["src/app.css"],
);
console.log("example ok");

// ES モジュールの各構文が、関数本体にしても同じ意味になることを確かめる。
const fixture = mkdtempSync(join(tmpdir(), "velix-forms-"));
// テスト終了時に、この実行で生成した一時プロジェクトだけを削除する。
process.once("exit", () => rmSync(fixture, { recursive: true, force: true }));
const files = {
	"src/App.tsx": `
import first, { count, bump as add } from "./lib";
import * as all from "./barrel";
import { isEven } from "./even";
import styles from "./a.module.css";
export { count } from "./lib";
const before = count;
add();
export const result = { first, before, after: count, all: Object.keys(all).sort(), early: all.early(2), short: { count }, even: isEven(4), scoped: /^box_[0-9a-f]{8}$/.test(styles.box) };
`,
	"src/a.module.css": `.box { color: red; }`,
	"src/lib.ts": `
export let count = 1;
/** 参照が反映されることを確かめるために値を更新する。 */
export function bump() { count += 1; }
export default "first";
`,
	"src/barrel.ts": `export * from "./lib"; export * as parity from "./even"; export { isEven as early }; import { isEven } from "./even";`,
	"src/even.ts": `import { isOdd } from "./odd"; export const isEven = (n: number): boolean => n === 0 || isOdd(n - 1);`,
	"src/odd.ts": `import { isEven } from "./even";
import styles from "./a.module.css"; export const isOdd = (n: number): boolean => n !== 0 && isEven(n - 1);`,
};

for (const [path, body] of Object.entries(files)) {
	mkdirSync(dirname(join(fixture, path)), { recursive: true });
	writeFileSync(join(fixture, path), body);
}

const forms = compile(fixture);
const app = createLoader(forms.modules, {})("src/App.tsx");
assert.deepEqual(JSON.parse(JSON.stringify(app.result)), {
	first: "first",
	before: 1,
	after: 2,
	all: ["bump", "count", "early", "parity"],
	short: { count: 2 },
	even: true,
	early: true,
	scoped: true,
});
assert.equal(app.count, 2);
console.log("module forms ok");
