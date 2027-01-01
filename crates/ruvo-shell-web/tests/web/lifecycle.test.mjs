// Web の起動・停止を DOM と Wasm の代役で検証し、停止後に残った購読と確保依頼を数える。

import assert from "node:assert/strict";
import { getEventListeners } from "node:events";
import { test } from "node:test";
import { Connection } from "../../web/connection.js";
import { WasmMemory } from "../../web/wasm-memory.js";

/** 入力と描画の初期化で必要な操作だけを受け取る。 */
class Element extends EventTarget {
	style = {};

	/** 表示属性は記録しない。 */
	setAttribute() {}

	/** 子要素の表示は不要。 */
	append() {}

	/** フォーカス移動は不要。 */
	focus() {}

	/** 親からの削除を受け取る。 */
	remove() {}

	/** 中間面の確保、再利用、解放に必要な Canvas 2D の操作だけを受け取る。 */
	getContext() {
		return {
			canvas: this,
			save: () => {},
			restore: () => {},
			setTransform: () => {},
			getTransform: () => ({ e: 0, f: 0 }),
			clearRect: () => {},
			drawImage: () => {},
		};
	}

	/** 一定の大きさの画面を返す。 */
	getBoundingClientRect() { return { width: 100, height: 100, left: 0, top: 0 }; }
}

/** 読み込む Wasm の代わりに、文字列の確保とイベントを記録する。 */
async function setup(t, visibilityState) {
	const canvas = new Element();
	const observed = new Set();
	const queries = [];
	const cancellations = [];
	const events = [];
	const allocations = [];
	const keys = [];
	const page = Object.assign(new EventTarget(), {
		visibilityState,
		body: new Element(),
		createElement: () => new Element(),
		getElementById: (id) => id === "ruvo-diagnostics" ? null : canvas,
	});
	const environment = {
		document: page,
		window: Object.assign(new EventTarget(), { devicePixelRatio: 1, visualViewport: new EventTarget() }),
		getComputedStyle: () => ({ fontSize: "16px" }),
		/** 監視中の項目を後で調べられるようにする。 */
		matchMedia() {
			const query = Object.assign(new EventTarget(), { matches: false });

			queries.push(query);
			return query;
		},
		ResizeObserver: class {
			/** 通知先を覚える。 */
			constructor(send) { this.send = send; }
			/** 初回の大きさをすぐに通知する。 */
			observe() {
				observed.add(this);
				this.send();
			}
			/** 購読の解除を記録する。 */
			disconnect() { observed.delete(this); }
		},
		requestAnimationFrame: () => 0,
		cancelAnimationFrame: (id) => cancellations.push(id),
	};

	for (const [key, value] of Object.entries(environment)) {
		const previous = Object.getOwnPropertyDescriptor(globalThis, key);

		Object.defineProperty(globalThis, key, { configurable: true, value });
		t.after(() => {
			if (previous) {
				Object.defineProperty(globalThis, key, previous);
			} else {
				delete globalThis[key];
			}
		});
	}

	let cursor = 0;
	const exports = {
		memory: { buffer: new ArrayBuffer(4096) },
		/** 確保した長さを記録して番地を返す。 */
		ruvo_alloc(length) {
			allocations.push(length);
			const pointer = cursor;

			cursor += length;
			return pointer;
		},
		ruvo_start: () => 1,
		ruvo_viewport: () => {},
		ruvo_language: () => {},
		ruvo_lifecycle: (active) => events.push(active),
		ruvo_key: (...args) => keys.push(args),
		ruvo_frame: () => { throw new Error("描画中に停止"); },
	};

	// 診断表示のモジュールは読み込み時に DOM を参照する。
	const { WasmHost } = await import("../../web/wasm-host.js");
	const { mount } = await import("../../web/surface.js");

	const load = t.mock.method(WasmHost.prototype, "load", async function () {
		this.exports = exports;
		this.memory = new WasmMemory(exports);
	});
	t.mock.method(console, "error", () => {});
	return { mount, load, canvas, observed, queries, cancellations, events, allocations, keys, exports };
}

test("起動時に用意した Engine を一度だけ渡し、継続して使うサービスから外す", async (t) => {
	const state = await setup(t, "visible");
	const module = new WebAssembly.Module(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]));
	const imports = () => ({});
	const host = await state.mount("", { module, imports });

	assert.equal(state.load.mock.callCount(), 1);
	assert.equal(state.load.mock.calls[0].arguments[0], module);
	assert.equal(host.services.imports, imports);
	assert.ok(!("module" in host.services));
	host.stop();
});

test("非表示の初期値と復帰を一度ずつ通知し、停止後は入力を受けず Wasm に確保を頼まない", async (t) => {
	const state = await setup(t, "hidden");
	let resumes = 0;
	const host = await state.mount("", {}, () => resumes++);

	assert.deepEqual(state.events, [0]);
	document.dispatchEvent(new Event("visibilitychange"));
	window.dispatchEvent(new Event("pagehide"));
	document.visibilityState = "visible";
	document.dispatchEvent(new Event("visibilitychange"));
	window.dispatchEvent(new Event("pageshow"));
	assert.deepEqual(state.events, [0, 1]);
	assert.equal(resumes, 1);

	/** 同じキーを押す。 */
	const send = () => window.dispatchEvent(Object.assign(new Event("keydown"), { key: "a", code: "KeyA" }));

	send();
	assert.equal(state.keys.length, 1);
	assert.deepEqual(state.allocations.slice(-2), [1, 4]);
	assert.equal(state.observed.size, 2);
	const wake = globalThis.__ruvoWake;

	wake();
	host.run("ruvo_frame");
	assert.equal(host.hasFailed, true);
	assert.equal(globalThis.__ruvoWake, undefined);
	assert.deepEqual(state.cancellations, [0]);
	assert.equal(state.observed.size, 0);
	assert.equal(getEventListeners(document, "visibilitychange").length, 0);
	assert.equal(getEventListeners(document, "copy").length, 0);
	assert.equal(getEventListeners(window, "keydown").length, 0);
	assert.equal(getEventListeners(window.visualViewport, "scroll").length, 0);
	assert.equal(getEventListeners(state.canvas, "pointerdown").length, 0);
	assert.ok(state.queries.every((query) => !getEventListeners(query, "change").length));
	state.allocations.length = 0;

	for (let i = 0; i < 100; i++) {
		send();
	}

	host.images.onLoad(1, 0, 0, "error");
	host.run("ruvo_message", "late");
	host.requestFrame();
	wake();
	assert.equal(state.keys.length, 1);
	assert.deepEqual(state.allocations, []);
	assert.equal(host.frame, null);
});

test("表示中の起動も同期し、文字列の確保中に例外が出たら次の確保をしない", async (t) => {
	const state = await setup(t, "visible");
	let resumes = 0;
	const host = await state.mount("", {}, () => resumes++);

	assert.deepEqual(state.events, [1]);
	assert.equal(resumes, 0);
	const failure = t.mock.method(state.exports, "ruvo_alloc", () => { throw new Error("確保失敗"); });

	host.run("ruvo_key", "a", "KeyA", 1, 0, 0);
	host.run("ruvo_message", "late");
	assert.equal(failure.mock.callCount(), 1);
	assert.equal(host.hasFailed, true);
	assert.deepEqual(state.keys, []);
});

test("開始できない場合も初期化済みの監視を解除する", async (t) => {
	const state = await setup(t, "visible");

	state.exports.ruvo_start = () => 0;
	assert.equal(await state.mount(""), null);
	assert.equal(state.observed.size, 0);
	assert.equal(getEventListeners(document, "visibilitychange").length, 0);
});

test("開発接続の準備中に停止したら遅れて届いた接続先を使わない", async (t) => {
	const connection = new Connection(async () => "ws://127.0.0.1:9999", {});
	const open = t.mock.method(connection, "open", () => {});
	const preparing = connection.connect();

	connection.stop();
	await preparing;
	await connection.connect();
	assert.equal(open.mock.callCount(), 0);
});

test("スクロール終了で別面を縮め、メモリ整理で両方の中間面を手放す", async (t) => {
	const state = await setup(t, "visible");
	const host = await state.mount("");
	const ffi = { ...host.createImports(), ...host.createDrawImports() };

	t.after(() => host.stop());

	/** 半透明のまとまりを 3 段重ねてから全部閉じる。 */
	function drawLayers(width, height) {
		ffi.draw_resize(width, height);

		for (let i = 0; i < 3; i++) {
			ffi.draw_push_opacity(0.5);
		}

		for (let i = 0; i < 3; i++) {
			ffi.draw_pop_opacity();
		}
	}

	drawLayers(390, 844);
	assert.equal(host.renderer.layers.length, 2);
	ffi.native_layout(0, 0, 390, 844, 2540, 0, 422);
	ffi.draw_target(1);
	drawLayers(1170, 5064);
	assert.equal(host.pageRenderer.layers.length, 0);
	drawLayers(1170, 3428);
	assert.equal(host.pageRenderer.layers.length, 1);

	const kept = [...host.renderer.layers, ...host.pageRenderer.layers];

	ffi.draw_trim();
	assert.equal(host.renderer.layers.length, 0);
	assert.equal(host.pageRenderer.layers.length, 0);
	assert.ok(kept.every(({ canvas }) => canvas.width === 1 && canvas.height === 1));
	assert.equal(host.native.canvas.height, 3428);

	drawLayers(1170, 3428);
	ffi.draw_target(0);
	ffi.native_end();
	assert.equal(host.pageRenderer.layers.length, 0);
	assert.equal(host.native.canvas.width, 1);
	assert.equal(host.native.canvas.height, 1);
	assert.equal(host.canvas.height, 844);

	// 次の一覧は同じ要素を再利用して描ける。
	ffi.native_layout(0, 0, 390, 844, 2540, 200, 422);
	ffi.draw_target(1);
	drawLayers(390, 1688);
	assert.equal(host.native.canvas.height, 1688);
	ffi.draw_target(0);
	host.stop();
	assert.equal(host.native.canvas.height, 1);
	assert.equal(host.pageRenderer.layers.length, 0);
});

test("スクロール中に読み上げ情報を受け取ったら前の更新予約を取り消す", async (t) => {
	const state = await setup(t, "visible");
	const host = await state.mount("");
	const ffi = host.createImports();
	const update = t.mock.method(host.accessibility, "update", () => {});
	const timers = new Map();
	let now = 0;
	let next = 0;

	t.after(() => host.stop());
	t.mock.method(performance, "now", () => now);
	t.mock.method(globalThis, "setTimeout", (_, delay) => {
		timers.set(++next, now + delay);
		return next;
	});
	t.mock.method(globalThis, "clearTimeout", (id) => timers.delete(id));

	for (let i = 0; i <= 10; i++) {
		now = i * 95;
		ffi.semantics_later();
	}

	assert.deepEqual([...timers.values()], [1000]);
	ffi.semantics(0, 0);
	assert.equal(update.mock.callCount(), 1);
	assert.equal(timers.size, 0);
	ffi.semantics_later();
	assert.deepEqual([...timers.values()], [now + 150]);
	host.stop();
	assert.equal(timers.size, 0);
});
