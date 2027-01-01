// Engine の先行取得と、単独での起動のどちらでも同じ wasm を一度だけ読み込む。

import assert from "node:assert/strict";
import { test } from "node:test";
import { compileEngine } from "../../web/engine.js";

/** ヘッダーだけを持つ有効な wasm。インスタンス化には実際の WebAssembly を使う。 */
function emptyWasm() {
	return new Response(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]), {
		headers: { "Content-Type": "application/wasm" },
	});
}

/** 描画や入力の初期化をせず、Engine の読み込みだけを試す。 */
async function loader(t) {
	Object.assign(globalThis, { document: { getElementById: () => null } });
	t.after(() => Reflect.deleteProperty(globalThis, "document"));

	const { WasmHost } = await import("../../web/wasm-host.js");

	return {
		signal: new AbortController().signal,
		createImports: () => ({}),
		createDrawImports: () => ({}),
		load: WasmHost.prototype.load,
	};
}

test("先にコンパイルした Engine はホストへの接続時に取り直さない", async (t) => {
	const request = t.mock.method(globalThis, "fetch", async () => emptyWasm());
	const { signal } = new AbortController();
	const module = await compileEngine(signal);
	const host = await loader(t);

	await host.load(module);
	assert.ok(host.exports);
	assert.equal(request.mock.callCount(), 1);

	const [url, options] = request.mock.calls[0].arguments;

	assert.equal(url.href, new URL("../../web/ruvo-shell-web.wasm", import.meta.url).href);
	assert.equal(options.signal, signal);
});

test("画面を単独で使う場合はホストの停止で取り消せる形で読み込む", async (t) => {
	const request = t.mock.method(globalThis, "fetch", async () => emptyWasm());
	const host = await loader(t);

	await host.load("/sub/engine.wasm");
	assert.equal(request.mock.callCount(), 1);
	assert.deepEqual(request.mock.calls[0].arguments, ["/sub/engine.wasm", { signal: host.signal }]);
});

test("取得失敗時は状態と URL を伝え、次の起動で失敗を使い回さない", async (t) => {
	const request = t.mock.method(globalThis, "fetch", async () => emptyWasm());
	const { signal } = new AbortController();

	request.mock.mockImplementationOnce(async () => new Response(null, { status: 404 }));
	await assert.rejects(compileEngine(signal, "/app/missing.wasm"), /404.*\/app\/missing\.wasm/);
	assert.ok(await compileEngine(signal) instanceof WebAssembly.Module);
	assert.equal(request.mock.callCount(), 2);
});

test("MIME 型の誤りと不正な wasm はエラーにし、同じ URL を取り直さない", async (t) => {
	const request = t.mock.method(globalThis, "fetch", async () => new Response("not wasm"));
	const { signal } = new AbortController();

	await assert.rejects(compileEngine(signal), TypeError);
	request.mock.mockImplementationOnce(async () => new Response("broken", {
		headers: { "Content-Type": "application/wasm" },
	}));
	await assert.rejects(compileEngine(signal), WebAssembly.CompileError);
	assert.equal(request.mock.callCount(), 2);
});
