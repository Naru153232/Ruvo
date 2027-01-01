// 配布時にだけ置く起動用の JS が破損・欠落しても、白い画面で止めない。

import assert from "node:assert/strict";
import { copyFile, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

/** Engine と診断の取得に失敗させ、ほかのファイルは読み込める状態にする。 */
async function entry(t) {
	const dir = await mkdtemp(join(tmpdir(), "ruvo-entry-"));

	t.after(() => rm(dir, { recursive: true }));
	await copyFile(new URL("../../packaged/main.js", import.meta.url), join(dir, "main.mjs"));

	for (const name of ["application.js", "features.js", "entry-path.js", "surface.js"]) {
		await writeFile(join(dir, name), "");
	}

	return pathToFileURL(join(dir, "main.mjs"));
}

test("起動と診断の JS が届かなくても、停止して再読み込みできる", async (t) => {
	const url = await entry(t);
	const { promise, resolve } = Promise.withResolvers();
	const target = {
		hidden: true,
		/** 代わりの表示と再読み込みボタンがそろうまで待つ。 */
		replaceChildren: (...items) => resolve(items),
	};
	const request = t.mock.method(globalThis, "fetch", async () => new Response("{}"));
	const reload = t.mock.fn();

	t.mock.method(console, "error", () => {});
	globalThis.document = {
		getElementById: (id) => id === "ruvo-diagnostics" ? target : null,
		createElement: () => new EventTarget(),
	};
	globalThis.location = { reload };
	t.after(() => {
		delete globalThis.document;
		delete globalThis.location;
	});

	await import(url.href);
	const [text, retry] = await promise;

	assert.equal(target.hidden, false);
	assert.match(text.textContent, /engine\.js/);
	const calls = request.mock.calls.map((call) => call.arguments);

	assert.deepEqual(calls.map(([url]) => url.pathname.split("/").pop()), [
		"ruvo-shell-web.wasm",
		"resources.json",
	]);
	assert.ok(calls.every(([, options]) => options.signal.aborted));
	retry.dispatchEvent(new Event("click"));
	assert.equal(reload.mock.callCount(), 1);
});
