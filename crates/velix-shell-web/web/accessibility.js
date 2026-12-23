/**
 * Canvas に描いた要素のラベル、位置、操作を支援技術へ公開する。
 * 通常のタッチやマウス入力は下の Canvas に届き、ヒット判定は共通 Engine が行う。
 */

import { createEditor } from "./text-input.js";

/**
 * @typedef {object} Item 共通 Engine の読み上げ要素
 * @property {string} id 64 ビットの十進文字列
 * @property {string} role WAI-ARIA の役割。文字だけの要素では "text"
 * @property {boolean} pressable 押すとクリックになるか
 * @property {string} label 表示名
 * @property {string | null} value 非公開の値には null
 * @property {[number, number, number, number]} bounds 左、上、幅、高さ
 * @property {boolean} disabled 操作不可か
 * @property {boolean} focused Engine にフォーカスがあるか
 * @property {boolean} [multiline] 改行を入れられる入力欄か
 */

/**
 * 数値への変換で桁を失わずに、WASM 引数の 2 つの整数へ分ける。
 *
 * @param {string} id 要素番号
 * @returns {[number, number]} 下位、上位の順
 */
export function splitId(id) {
	const value = BigInt(id);

	return [Number(value & 0xffffffffn), Number(value >> 32n)];
}

/** 同じ要素の DOM を維持して、画面更新のたびに読み上げ位置が戻るのを防ぐ。 */
export class Accessibility {
	/**
	 * 描画用 Canvas と同じ座標系に、操作を受け付ける要素を並べる。
	 *
	 * @param {(low: number, high: number) => void} activate 押下の通知先
	 */
	constructor(activate) {
		this.activate = activate;
		this.root = document.createElement("div");
		this.root.id = "velix-accessibility";
		document.body.append(this.root);
		/** @type {Map<string, HTMLElement>} */
		this.elements = new Map();
		/** @type {string | null} */
		this.pending = null;
	}

	/**
	 * 入力欄のフォーカス変更が WASM の呼び出しに再入しないよう、処理後にまとめて反映する。
	 *
	 * @param {string} json 公開用の要素一覧
	 */
	update(json) {
		if (this.pending === null) {
			queueMicrotask(() => this.flush());
		}

		this.pending = json;
	}

	/** 通常は描画後に、入力を開始するときは Rust が借用を終えた直後に反映する。 */
	flush() {
		const latest = this.pending;

		this.pending = null;

		if (latest !== null) {
			this.render(JSON.parse(latest));
		}
	}

	/**
	 * 番号を 64 ビットのまま照合し、別の欄へ値や選択を渡さない。
	 * @param {number} low 番号の下位
	 * @param {number} high 番号の上位
	 * @returns {HTMLInputElement | null} 該当する欄が未公開の場合は null
	 */
	editor(low, high) {
		this.flush();
		const id = (BigInt(high >>> 0) << 32n) | BigInt(low >>> 0);
		const element = /** @type {HTMLInputElement | undefined} */ (this.elements.get("textbox-" + id));

		return element && !element.disabled ? element : null;
	}

	/**
	 * ボタンと入力欄はブラウザ標準の要素を使う。フォーカス順は共通 Engine が制御する。
	 *
	 * @param {Item} item 読み上げ要素
	 * @returns {HTMLElement} 作成した要素
	 */
	create(item) {
		const element = item.role === "textbox" ? createEditor(item.multiline)
			: document.createElement(item.pressable ? "button" : "span");

		if (!["button", "textbox", "text"].includes(item.role)) {
			element.setAttribute("role", item.role);
		}

		// 押せない部品も、Engine と同じフォーカスを受け取れるようにする。
		element.tabIndex = -1;

		if (item.pressable || item.role === "textbox") {
			const id = splitId(item.id);
			/** 支援技術が読み上げ用の欄へ直接フォーカスを移した場合も編集を開始する。 */
			const activate = () => {
				if (element.isConnected && element.id !== "velix-text-input"
					&& element.getAttribute("aria-disabled") !== "true") {
					this.activate(...id);
				}
			};

			element.addEventListener("click", activate);

			if (item.role === "textbox") {
				element.addEventListener("focus", activate);
			}
		}

		return element;
	}

	/**
	 * 入力欄の値と操作の可否をそろえる。編集中の欄の値には触れない。
	 *
	 * @param {HTMLInputElement} element 入力欄
	 * @param {Item} item 読み上げ要素
	 */
	updateField(element, item) {
		const value = item.value ?? "";

		element.disabled = item.disabled;

		if (element.id === "velix-text-input") {
			return;
		}

		if (!item.multiline) {
			element.type = item.value === null ? "password" : "text";
		}

		if (element.value !== value) {
			element.value = value;
		}
	}

	/**
	 * 変更された要素の表示名、値、位置、順序を同期する。アプリの文字を HTML として解釈しない。
	 *
	 * @param {Item[]} items 表示順の要素
	 */
	render(items) {
		const next = new Map();
		/** @type {HTMLElement | null} */
		let focused = null;

		for (const item of items) {
			if (item.role === "img" && !item.label) {
				continue;
			}

			const key = item.role + "-" + item.id;
			const element = this.elements.get(key) ?? this.create(item);

			next.set(key, element);
			const [x, y, width, height] = item.bounds;

			element.style.left = x + "px";
			element.style.top = y + "px";
			element.style.width = Math.max(0, width) + "px";
			element.style.height = Math.max(0, height) + "px";

			if (item.pressable || item.role === "text" || item.role === "heading") {
				if (element.textContent !== item.label) {
					element.textContent = item.label;
				}
			} else {
				element.setAttribute("aria-label", item.label);

				// 編集中の値と選択、IME の変換範囲は TextInput が管理する。
				if (item.role === "textbox") {
					this.updateField(/** @type {HTMLInputElement} */ (element), item);
				}
			}

			if (item.pressable || item.role === "textbox") {
				element.setAttribute("aria-disabled", String(item.disabled));

				if (element instanceof HTMLButtonElement) {
					element.disabled = item.disabled;
				}
			}

			// 前のボタンに残ると、空白キーでそのボタンが押される。
			if (item.role !== "textbox" && item.focused && !item.disabled) {
				focused = element;
			}
		}

		for (const [key, element] of this.elements) {
			if (!next.has(key)) {
				element.remove();
			}
		}

		// 編集中の欄を挿入し直すとフォーカスや変換範囲を失う。他の要素だけを後ろから並べる。
		/** @type {HTMLElement | null} */
		let before = null;

		for (const element of Array.from(next.values()).reverse()) {
			if (element !== document.activeElement
				&& (!element.isConnected || element.nextElementSibling !== before)) {
				this.root.insertBefore(element, before);
			}

			before = element;
		}

		this.elements = next;

		if (focused && focused !== document.activeElement && document.hasFocus()) {
			focused.focus({ preventScroll: true });
		}
	}
}
