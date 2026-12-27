/**
 * ブラウザと Node.js の機能の代わりを、標準の機能がない環境で動かして確かめる。
 * 通信はしない。`ruvo/operation` は、答えを返さないホストに置き換える。
 *
 * 使い方: node scripts/verify-node-globals.ts
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { createContext, runInContext } from "node:vm";

const folder = join(import.meta.dirname, "../crates/ruvo-compiler/src/node");
/** ホストに届いた依頼の数。 */
const sent = { count: 0 };
// 新しい context には JavaScript そのものの機能だけがある。どのホストも持つものを足す。
const context = createContext({ setTimeout, clearTimeout, queueMicrotask, performance, console });
const modules = new Map<string, { exports: Record<string, unknown> }>([
	["ruvo/operation", {
		exports: {
			deviceError: (error: Error) => error,
			host: () => ({ hostInfo: { network: true } }),
			submit() {
				sent.count++;
				return () => {};
			},
		},
	}],
]);

/** `import` と `export` を、コンパイラと同じ意味の `require` と代入に置き換える。 */
function convert(source: string): string {
	const names: string[] = [];
	const body = source
		.replace(/^import (\{[^}]*\}) from ("[^"]+");/gm, "const $1 = require($2);")
		.replace(/^import ("[^"]+");/gm, "require($1);")
		.replace(/^export function (\w+)/gm, (_, name: string) => {
			names.push(name);
			return `function ${name}`;
		});

	return `${names.map((name) => `exports.${name} = ${name};`).join("")}${body}`;
}

/** 代わりのモジュールを、id から一度だけ読み込む。 */
function load(id: string): Record<string, unknown> {
	const known = modules.get(id);

	if (known) {
		return known.exports;
	}

	const module = { exports: {} };
	const path = `${id.replace("ruvo-web:", "web/").replace("ruvo-node:", "")}.js`;
	const code = convert(readFileSync(join(folder, path), "utf8"));

	modules.set(id, module);
	runInContext(`(function (module, exports, require) {${code}\n})`, context, { filename: path })(
		module, module.exports, load,
	);
	return module.exports;
}

/** 代わりの中で式を動かし、結果を文字列の JSON で受け取る。 */
async function run(code: string): Promise<unknown> {
	const work = runInContext(`(async (require) => { ${code} })`, context)(load);
	const late = new Promise((_, reject) => {
		setTimeout(() => reject(new Error(`No answer: ${code}`)), 2000).unref();
	});

	return JSON.parse(JSON.stringify(await Promise.race([work, late]) ?? null));
}

// ほかのモジュールが読み込む前に、util だけで使えることを確かめる。
assert.equal(await run('return new (require("ruvo-node:util").TextEncoder)().encode("あ").length;'), 3);

for (const id of ["ruvo-web:fetch", "ruvo-web:clone"]) {
	load(id);
}

// 7 件目は枠を待つ。中止したら、ほかの通信が終わらなくてもすぐに失敗する。
assert.equal(await run(`
	const stop = new AbortController();
	for (let index = 0; index < 6; index++) { fetch("https://example.com/").catch(() => {}); }
	const queued = fetch("https://example.com/", { signal: stop.signal });
	setTimeout(() => stop.abort(), 10);
	return queued.catch((error) => error.name);
`), "AbortError");
assert.equal(sent.count, 6);

// 変換の終わりと始まりの失敗は、読む側にも伝わる。
for (const [name, code] of [
	["flush", "flush() { throw new Error('bad'); }"],
	["flush", "async flush() { throw new Error('bad'); }"],
	["start", "async start() { throw new Error('bad'); }"],
]) {
	assert.equal(await run(`
		const source = new ReadableStream({ start(controller) { controller.close(); } });
		return source.pipeThrough(new TransformStream({ ${code} })).getReader().read()
			.then(() => "done", (error) => error.message);
	`), "bad", name);
}

assert.deepEqual(await run(`
	const stream = ReadableStream.from(["a", "b"]).pipeThrough(new TransformStream({
		transform(value, controller) { controller.enqueue(value + value); },
		flush(controller) { controller.enqueue("end"); },
	}));
	const parts = [];
	for await (const part of stream) { parts.push(part); }
	return parts;
`), ["aa", "bb", "end"]);

// 本文は、どの方法で読んでも一度だけ読める。
assert.deepEqual(await run(`
	const direct = new Response("abc");
	const before = direct.bodyUsed;
	const reader = direct.body.getReader();
	await reader.read();
	reader.releaseLock();
	let cloned = true;
	try { direct.clone(); } catch { cloned = false; }
	const helper = new Response("abc");
	await helper.text();
	const empty = new Response(null);
	await empty.text();
	const copied = new Response("abc");
	const copy = copied.clone();
	const touched = new Response("abc");
	touched.body;
	const streamed = new Response(ReadableStream.from([new Uint8Array([97])]));
	const pair = streamed.clone();
	return [
		before, direct.bodyUsed, cloned, await direct.text().catch((error) => error.name),
		helper.bodyUsed, helper.body.locked, empty.bodyUsed, empty.body,
		await copied.text(), await copy.text(), touched.bodyUsed, await touched.text(),
		await streamed.text(), await pair.text(),
	];
`), [false, true, false, "TypeError", true, true, false, null, "abc", "abc", false, "abc", "a", "a"]);

// 中身の違うバイト列は、同じと扱わない。
assert.deepEqual(await run(`
	const { isDeepStrictEqual: same } = require("ruvo-node:util");
	const of = (...bytes) => new Uint8Array(bytes).buffer;
	return [
		same(of(1), of(1)), same(of(1), of(2)), same(of(1), of(1, 2)),
		same(new DataView(of(9, 1), 1), new DataView(of(1))), same(new DataView(of(1)), new DataView(of(2))),
	];
`), [true, false, false, true, false]);

// Blob と File は、中身と種類を保って写す。
assert.deepEqual(await run(`
	const file = new File(["payload"], "a.txt", { type: "text/plain", lastModified: 5 });
	const { a, b } = structuredClone({ a: new Blob(["x"], { type: "text/css" }), b: file });
	return [a instanceof Blob, a instanceof File, a.type, await a.text(),
		b instanceof File, b !== file, b.name, b.type, b.lastModified, await b.text()];
`), [true, false, "text/css", "x", true, true, "a.txt", "text/plain", 5, "payload"]);

console.log("OK");
// 答えない通信を残したまま終える。
process.exit(0);
