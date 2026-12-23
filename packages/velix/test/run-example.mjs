// Compiles examples/hello with velix-compiler and runs the result against the
// mock host, loading modules by id the way the engine does.
// Run with: node --experimental-strip-types --experimental-vm-modules test/run-example.mjs
import { execFileSync } from "node:child_process";
import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import vm from "node:vm";
import { installMockHost } from "./mock-host.ts";

const repo = fileURLToPath(new URL("../../..", import.meta.url));
const json = execFileSync("cargo", ["run", "-q", "-p", "velix-compiler", "--example", "dump", "--", "examples/hello"], {
  cwd: repo,
  encoding: "utf8",
});
const update = JSON.parse(json);

const host = installMockHost();
globalThis.__velix.viewport = { width: 390, height: 844, safeArea: { top: 47, bottom: 34 } };
// A bare context has only the language built-ins: no Node or DOM APIs.
const context = vm.createContext({ __velix: globalThis.__velix });
const modules = new Map(update.modules.map((m) => [m.id, new vm.SourceTextModule(m.code, { identifier: m.id, context })]));
const entry = modules.get(update.entry);
await entry.link((specifier) => modules.get(specifier) ?? assert.fail(`unknown module ${specifier}`));
await entry.evaluate();

const button = host.find((n) => n.tag === "button");
host.emit(button.id, "click", { x: 1, y: 1 });
console.log(host.dump());
assert.match(host.dump(), /"390"" × ""844"/);
assert.match(host.dump(), /"Count: ""1"/);
assert.deepEqual(update.styles.map((s) => s.id), ["src/app.css"]);
console.log("example ok");
