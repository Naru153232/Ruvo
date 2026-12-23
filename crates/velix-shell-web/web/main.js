/**
 * Web ホストの入口。Engine を読み込み、入力、画面の変化、開発サーバーをつなぐ。
 */

import { Connection } from "./connection.js";
import { showDiagnostic } from "./diagnostics.js";
import { loadSettings } from "./settings.js";
import { mount } from "./surface.js";

/** この回数だけ続けてつながらなければ、開発者に知らせる。 */
const FAILURES_BEFORE_NOTICE = 3;

/**
 * グローバルで評価する。
 *
 * @param {string} name エラーの位置と開発者ツールに出す名前
 * @param {string} code スクリプト
 */
export function evaluate(name, code) {
	// 変数に入れて呼ぶと、この関数のスコープではなくグローバルで評価される。
	const globalEval = eval;
	globalEval(`${code}\n//# sourceURL=${name}`);
}

/** ページを開始する。 */
async function start() {
	const settings = await loadSettings();
	if (!settings) {
		showDiagnostic("接続先がありません。`velix dev web` が開いた URL から開いてください。");
		return;
	}
	/** @type {import("./wasm-host.js").WasmHost | null} */
	let host = null;
	/** @type {number | null} */
	let pending = null;
	const connection = new Connection(settings.url, {
		onOpen: () => host?.run("velix_connected"),
		onMessage: (text) => host?.run("velix_message", ...host.memory.writeString(text)),
		onClose: (failures) => {
			if (failures === FAILURES_BEFORE_NOTICE) {
				showDiagnostic("開発サーバーにつながりません。`velix dev web` が動いているか確認してください。");
			}
		},
	});
	host = await mount(settings.token, {
		/** 開発用の wasm にだけ送信とモジュールの評価を提供する。 */
		imports(engine) {
			return {
				send(text, length) {
					const message = engine.memory.readString(text, length);
					const event = JSON.parse(message);
					if (event.type === "applied") pending = event.rev;
					connection.send(message);
				},
				js_eval(name, nameLength, code, codeLength) {
					const file = engine.memory.readString(name, nameLength);
					const source = engine.memory.readString(code, codeLength);
					return engine.runScript(file, () => {
						evaluate(file, source);
						return "";
					});
				},
			};
		},
		/** 描画の次の表示機会に完了を伝える。 */
		afterFrame() {
			if (pending === null) return;
			const rev = pending;
			pending = null;
			requestAnimationFrame(() => connection.send(JSON.stringify({ type: "presented", rev })));
		},
	}, () => { if (host) connection.connect(); });
	if (host) {
		// 同じポートを別のプロジェクトに再利用しても、以前の設定を引き継がない。
		if (settings.storageScope) {
			/** @type {any} */ (globalThis).__velix.storageScope = settings.storageScope;
		}
		connection.connect();
	}
}

start().catch((error) => {
	console.error(error);
	showDiagnostic(String(error));
});
