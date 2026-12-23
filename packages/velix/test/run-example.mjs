// Compiles examples/hello with velix-compiler and runs the result against the
// mock host, loading modules by id the way the engine does.
// Run with: node --experimental-strip-types test/run-example.mjs
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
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
// A bare context has only the language built-ins: no Node or DOM APIs.
createLoader(update.modules, { __velix: globalThis.__velix })(update.entry);

const button = host.find((n) => n.tag === "button");
host.emit(button.id, "click", { x: 1, y: 1 });
console.log(host.dump());
assert.match(host.dump(), /"390"" × ""844"/);
assert.match(host.dump(), /"Count: ""1"/);
assert.deepEqual(update.styles.map((s) => s.id), ["src/app.css"]);
console.log("example ok");

// ES モジュールの各構文が、関数本体にしても同じ意味になることを確かめる。
const fixture = mkdtempSync(join(tmpdir(), "velix-forms-"));
const files = {
	"src/App.tsx": `
import first, { count, bump as add } from "./lib";
import * as all from "./barrel";
import { isEven } from "./even";
export { count } from "./lib";
const before = count;
add();
export const result = { first, before, after: count, all: Object.keys(all).sort(), short: { count }, even: isEven(4) };
`,
	"src/lib.ts": `
export let count = 1;
export function bump() { count += 1; }
export default "first";
`,
	"src/barrel.ts": `export * from "./lib"; export * as parity from "./even";`,
	"src/even.ts": `import { isOdd } from "./odd"; export const isEven = (n: number): boolean => n === 0 || isOdd(n - 1);`,
	"src/odd.ts": `import { isEven } from "./even"; export const isOdd = (n: number): boolean => n !== 0 && isEven(n - 1);`,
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
	all: ["bump", "count", "parity"],
	short: { count: 2 },
	even: true,
});
assert.equal(app.count, 2);
console.log("module forms ok");
