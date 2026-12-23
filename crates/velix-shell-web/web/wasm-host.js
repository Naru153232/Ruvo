/**
 * WebAssembly の Engine を読み込み、ブラウザの機能とつなぐ。
 *
 * 主な機能
 * - Engine が呼ぶ関数の提供。並びは src/wasm/ffi.rs と一致させること
 * - 画面更新とタイマーの依頼のまとめ
 * - Engine が停止した後の呼び出しの抑止
 */

import { CanvasRenderer } from "./canvas-renderer.js";
import { showDiagnostic } from "./diagnostics.js";
import { Fonts } from "./fonts.js";
import { Images } from "./images.js";
import { call, encodeError, evaluate } from "./script-host.js";
import { WasmMemory } from "./wasm-memory.js";

const SHAPE_LENGTH = 8;
const LOG_METHODS = /** @type {const} */ (["debug", "info", "warn", "error"]);

/**
 * @typedef {object} HostServices ページ側が用意する機能
 * @property {(text: string) => void} send 開発サーバーへ送る
 * @property {(text: string, numbers: number[]) => void} startTextInput 文字入力を始める、または更新する
 * @property {() => void} stopTextInput 文字入力を終える
 */

/** @typedef {Record<string, (...args: number[]) => number | void>} ImportTable Engine に渡す関数 */

/** 動いている Engine。 */
export class WasmHost {
	/**
	 * 部品を用意する。Engine は `load` で読み込む。
	 *
	 * @param {HTMLCanvasElement} canvas 描画面
	 * @param {HostServices} services ページ側の機能
	 */
	constructor(canvas, services) {
		this.canvas = canvas;
		this.services = services;
		this.renderer = new CanvasRenderer(canvas);
		this.fonts = new Fonts(() => this.run("velix_fonts_loaded"));
		this.images = new Images((id, width, height, error) => {
			this.run("velix_image_loaded", id, width, height, ...this.memory.writeString(error));
		});
		/** @type {WasmMemory} `load` が終わるまでは使えない。 */
		this.memory = /** @type {any} */ (null);
		this.isFrameRequested = false;
		this.wakeTimer = 0;
		this.hasFailed = false;
		/** @type {number | null} 次に描く画面に含まれる最新の更新。 */
		this.pendingRevision = null;
	}

	/**
	 * Engine を読み込む。
	 *
	 * @param {string | URL} url wasm の場所
	 */
	async load(url) {
		const response = await fetch(url);
		if (!response.ok) {
			throw new Error(`Engine を取得できません（${response.status}）: ${url}`);
		}
		const imports = { velix: { ...this.createImports(), ...this.createDrawImports() } };
		const { instance } = await WebAssembly.instantiateStreaming(response, imports);
		/** @type {any} */
		this.exports = instance.exports;
		this.memory = new WasmMemory(this.exports);
	}

	/**
	 * Engine の関数を呼ぶ。
	 *
	 * 停止した Engine は内部の状態が壊れているため、一度でも例外が出たら以後は呼ばない。
	 *
	 * @param {string} name 関数の名前
	 * @param {...number} args 引数
	 * @returns {number} 戻り値。呼べなければ 0
	 */
	run(name, ...args) {
		if (this.hasFailed) {
			return 0;
		}
		try {
			return this.exports[name](...args) ?? 0;
		} catch (error) {
			this.hasFailed = true;
			console.error(error);
			const element = document.getElementById("velix-diagnostics");
			if (element?.hidden) {
				showDiagnostic(`Engine が停止しました。再読み込みしてください。\n${error}`);
			}
			return 0;
		}
	}

	/** 次の画面更新で 1 回だけ描く。 */
	requestFrame() {
		if (this.isFrameRequested) {
			return;
		}
		this.isFrameRequested = true;
		requestAnimationFrame(() => {
			this.isFrameRequested = false;
			const revision = this.pendingRevision;
			this.pendingRevision = null;
			this.run("velix_frame");
			if (revision !== null && !this.hasFailed) {
				// Canvas への描画命令を発行した後、ブラウザに表示機会が一度あったことを伝える。
				requestAnimationFrame(() => {
					this.services.send(JSON.stringify({ type: "presented", rev: revision }));
				});
			}
		});
	}

	/**
	 * 指定した時間の後に Engine を起こす。前の依頼は取り消す。
	 *
	 * @param {number} delay ミリ秒。負なら取り消すだけ
	 */
	wakeAfter(delay) {
		clearTimeout(this.wakeTimer);
		if (delay >= 0) {
			this.wakeTimer = setTimeout(() => this.run("velix_wake"), delay);
		}
	}

	/**
	 * アプリの JS を動かし、結果かエラーを Engine に渡す。
	 *
	 * @param {string} name エラーの位置に使う名前
	 * @param {() => string} work 処理
	 * @returns {number} 成功なら 1
	 */
	runScript(name, work) {
		let result;
		let isOk = 1;
		try {
			result = work();
		} catch (error) {
			result = encodeError(error, name);
			isOk = 0;
		}
		this.exports.velix_set_result(...this.memory.writeString(result));
		return isOk;
	}

	/**
	 * 描画以外の、Engine が呼ぶ関数を作る。
	 *
	 * @returns {ImportTable} 関数の一覧
	 */
	createImports() {
		const { fonts, images, services } = this;
		/** @type {(pointer: number, length: number) => string} */
		const read = (pointer, length) => this.memory.readString(pointer, length);
		/** @type {ImportTable} */
		const table = {
			now: () => performance.now(),
			request_frame: () => this.requestFrame(),
			wake_after: (delay) => this.wakeAfter(delay),
			send: (text, length) => {
				const message = read(text, length);
				const event = JSON.parse(message);
				if (event.type === "applied") this.pendingRevision = event.rev;
				services.send(message);
			},
			log: (level, text, length) => {
				console[LOG_METHODS[level] ?? "log"](read(text, length));
			},
			diagnostic: (text, length) => {
				showDiagnostic(read(text, length) || null);
			},
			set_cursor: (name, length) => {
				this.canvas.style.cursor = read(name, length);
			},
			write_clipboard: (text, length) => {
				navigator.clipboard?.writeText(read(text, length)).catch((error) => {
					console.warn(`クリップボードに書けません: ${error}`);
				});
			},
			text_input_start: (text, length, numbers, count) => {
				const values = Array.from(this.memory.readFloats(numbers, count));
				services.startTextInput(read(text, length), values);
			},
			text_input_stop: () => services.stopTextInput(),
			load_image: (id, source, length) => {
				images.load(id, read(source, length));
			},
			load_image_data: (id, data, length) => {
				images.loadData(id, this.memory.copyBytes(data, length));
			},
			release_image: (id) => images.release(id),
			js_eval: (name, nameLength, code, codeLength) => {
				const file = read(name, nameLength);
				const source = read(code, codeLength);
				return this.runScript(file, () => {
					evaluate(file, source);
					return "";
				});
			},
			js_call: (name, nameLength, argument, argumentLength) => {
				const method = read(name, nameLength);
				const value = read(argument, argumentLength);
				return this.runScript("", () => call(method, value));
			},
			font_register: (css, length) => fonts.register(read(css, length)),
			font_add: (family, familyLength, weight, weightLength, isItalic, data, length) => {
				const bytes = this.memory.copyBytes(data, length);
				const [name, range] = [read(family, familyLength), read(weight, weightLength)];
				return Number(fonts.add(name, range, isItalic !== 0, bytes));
			},
			font_width: (font, letterSpacing, text, length) => fonts.width(font, read(text, length), letterSpacing),
			font_ascent: (font) => fonts.ascent(font),
			font_descent: (font) => fonts.descent(font),
		};
		return table;
	}

	/**
	 * 描画のために Engine が呼ぶ関数を作る。
	 *
	 * @returns {ImportTable} 関数の一覧
	 */
	createDrawImports() {
		const { renderer, fonts, images } = this;
		/** @type {(pointer: number, count?: number) => Float32Array} */
		const floats = (pointer, count = SHAPE_LENGTH) => this.memory.readFloats(pointer, count);
		/** @type {ImportTable} */
		const table = {
			draw_resize: (width, height) => renderer.resize(width, height),
			draw_trim: () => renderer.trim(),
			draw_begin: (scale, background) => {
				renderer.begin(scale, background);
			},
			draw_fill: (shape, color) => {
				renderer.fill(floats(shape), color);
			},
			draw_gradient: (shape, line, offsets, colors, count) => {
				const values = this.memory.readInts(colors, count);
				renderer.fillGradient(floats(shape), floats(line, 4), floats(offsets, count), values);
			},
			draw_ring: (outer, inner, color) => {
				renderer.ring(floats(outer), floats(inner), color);
			},
			draw_quad: (points, color) => {
				renderer.quad(floats(points), color);
			},
			draw_shadow: (shape, blur, color, cutout) => renderer.shadow(floats(shape), blur, color, cutout ? floats(cutout) : null),
			draw_text: (font, text, length, x, y, color, letterSpacing) => {
				const value = this.memory.readString(text, length);
				renderer.text(value, fonts.list[font], x, y, color, letterSpacing);
			},
			draw_image: (id, rect, clip) => {
				const image = images.get(id);
				if (image) {
					renderer.image(image, floats(rect, 4), floats(clip));
				}
			},
			draw_push_clip: (shape) => renderer.pushClip(floats(shape)),
			draw_push_transform: (matrix) => renderer.pushTransform(floats(matrix, 6)),
			draw_pop: () => renderer.pop(),
			draw_push_opacity: (opacity) => renderer.pushOpacity(opacity),
			draw_pop_opacity: () => renderer.popOpacity(),
		};
		return table;
	}
}
