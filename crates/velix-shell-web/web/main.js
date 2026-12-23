/**
 * Web ホストの入口。Engine を読み込み、入力、画面の変化、開発サーバーをつなぐ。
 */

import { Connection } from "./connection.js";
import { showDiagnostic } from "./diagnostics.js";
import { modifierBits, watchKeyboard } from "./keyboard-input.js";
import { watchLifecycle } from "./lifecycle.js";
import { watchPointer } from "./pointer-input.js";
import { loadSettings } from "./settings.js";
import { TextInput } from "./text-input.js";
import { watchViewport } from "./viewport.js";
import { WasmHost } from "./wasm-host.js";

/** この回数だけ続けてつながらなければ、開発者に知らせる。 */
const FAILURES_BEFORE_NOTICE = 3;

/**
 * 画面の大きさと利用者の設定の変化を Engine に渡す。最初の値もここで渡る。
 *
 * @param {WasmHost} host Engine
 * @param {HTMLCanvasElement} canvas 描画面
 * @returns {Promise<void>} 最初の値を渡したら完了する
 */
function connectViewport(host, canvas) {
	const probe = /** @type {HTMLElement} */ (document.getElementById("velix-safe-area"));
	const dark = matchMedia("(prefers-color-scheme: dark)");
	const reduced = matchMedia("(prefers-reduced-motion: reduce)");
	return new Promise((resolve) => {
		/** @type {import("./viewport.js").Viewport | null} */
		let latest = null;
		/** 覚えている値をまとめて渡す。 */
		const send = () => {
			if (latest) {
				const { width, height, scale, safeArea, keyboardHeight } = latest;
				const flags = [Number(dark.matches), Number(reduced.matches)];
				host.run("velix_viewport", width, height, scale, ...safeArea, keyboardHeight, ...flags);
				resolve();
			}
		};
		dark.addEventListener("change", send);
		reduced.addEventListener("change", send);
		watchViewport(canvas, probe, (viewport) => {
			latest = viewport;
			send();
		});
	});
}

/**
 * ポインター、キー、フォーカスを Engine に渡す。
 *
 * @param {WasmHost} host Engine
 * @param {HTMLCanvasElement} canvas 描画面
 */
function connectInput(host, canvas) {
	watchPointer(canvas, {
		onPointer: ({ phase, id, kind, x, y, button, modifiers }) => {
			host.run("velix_pointer", phase, id, kind, x, y, button, modifiers);
		},
		onWheel: ({ x, y, deltaX, deltaY }) => {
			host.run("velix_wheel", x, y, deltaX, deltaY);
		},
	});
	watchKeyboard((event, isDown) => {
		const key = host.memory.writeString(event.key);
		const code = host.memory.writeString(event.code);
		const flags = [Number(isDown), Number(event.repeat), modifierBits(event)];
		return host.run("velix_key", ...key, ...code, ...flags) !== 0;
	});
	window.addEventListener("focus", () => host.run("velix_focus", 1));
	window.addEventListener("blur", () => host.run("velix_focus", 0));
}

/**
 * タブの表示状態と描画面の喪失に対応する。
 *
 * @param {WasmHost} host Engine
 * @param {HTMLCanvasElement} canvas 描画面
 * @param {Connection} connection 開発サーバー
 */
function connectLifecycle(host, canvas, connection) {
	watchLifecycle((isVisible) => {
		host.run("velix_lifecycle", Number(isVisible));
		if (isVisible) {
			host.requestFrame();
			connection.connect();
		}
	});
	canvas.addEventListener("contextrestored", () => host.requestFrame());
}

/** ページを開始する。 */
async function start() {
	const settings = await loadSettings();
	if (!settings) {
		showDiagnostic("接続先がありません。`velix dev web` が開いた URL から開いてください。");
		return;
	}
	const canvas = /** @type {HTMLCanvasElement} */ (document.getElementById("velix-surface"));
	const textInput = new TextInput(canvas, {
		onEdit: ({ value, selectionStart, selectionEnd, compositionStart, compositionEnd }) => {
			const text = host.memory.writeString(value);
			const ranges = [selectionStart, selectionEnd, compositionStart, compositionEnd];
			host.run("velix_edit", ...text, ...ranges);
		},
		onBlur: () => host.run("velix_edit_end"),
	});
	const connection = new Connection(settings.url, {
		onOpen: () => host.run("velix_connected"),
		onMessage: (text) => host.run("velix_message", ...host.memory.writeString(text)),
		onClose: (failures) => {
			if (failures === FAILURES_BEFORE_NOTICE) {
				showDiagnostic("開発サーバーにつながりません。`velix dev web` が動いているか確認してください。");
			}
		},
	});
	const host = new WasmHost(canvas, {
		send: (text) => connection.send(text),
		startTextInput: (text, numbers) => textInput.start(text, numbers),
		stopTextInput: () => textInput.stop(),
	});
	await host.load(new URL("velix-shell-web.wasm", import.meta.url));
	await connectViewport(host, canvas);
	if (!host.run("velix_start", ...host.memory.writeString(settings.token))) {
		return;
	}
	// アプリの非同期処理が画面を変えたとき、共通の JS がこれを呼ぶ。
	/** @type {any} */ (globalThis).__velixWake = () => host.wakeAfter(0);
	connectInput(host, canvas);
	connectLifecycle(host, canvas, connection);
	canvas.focus({ preventScroll: true });
	connection.connect();
}

start().catch((error) => {
	console.error(error);
	showDiagnostic(String(error));
});
