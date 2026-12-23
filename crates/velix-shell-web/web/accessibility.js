/**
 * Canvas に描いた要素のラベル、位置、操作を支援技術へ公開する。
 * 通常のタッチやマウス入力は下の Canvas に届き、ヒット判定は共通 Engine が行う。
 */

/**
 * @typedef {object} Item 共通 Engine の読み上げ要素
 * @property {string} id 64 ビットの十進文字列
 * @property {"button" | "textbox" | "text" | "img"} role 種類
 * @property {string} label 表示名
 * @property {string | null} value 非公開の値には null
 * @property {[number, number, number, number]} bounds 左、上、幅、高さ
 * @property {boolean} disabled 操作不可か
 * @property {boolean} focused Engine にフォーカスがあるか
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
			queueMicrotask(() => {
				const latest = this.pending;
				this.pending = null;
				if (latest !== null) this.render(JSON.parse(latest));
			});
		}
		this.pending = json;
	}

	/**
	 * ボタンはブラウザ標準の要素を使う。フォーカス順は共通 Engine が制御する。
	 *
	 * @param {Item} item 読み上げ要素
	 * @returns {HTMLElement} 作成した要素
	 */
	create(item) {
		const element = document.createElement(item.role === "button" ? "button" : "span");
		if (item.role === "textbox" || item.role === "img") element.setAttribute("role", item.role);
		if (item.role === "button" || item.role === "textbox") {
			const id = splitId(item.id);
			element.tabIndex = -1;
			element.addEventListener("click", () => {
				if (element.isConnected && element.getAttribute("aria-disabled") !== "true") {
					this.activate(...id);
				}
			});
		}
		return element;
	}

	/**
	 * 変更された要素の表示名、値、位置、順序を同期する。アプリの文字を HTML として解釈しない。
	 *
	 * @param {Item[]} items 表示順の要素
	 */
	render(items) {
		const next = new Map();
		const input = document.getElementById("velix-text-input");
		/** @type {HTMLElement | null} */
		let focused = null;
		let before = this.root.firstElementChild;
		for (const item of items) {
			if (item.role === "img" && !item.label) continue;
			if (item.role === "textbox" && item.focused && input && !input.hidden) {
				input.setAttribute("aria-label", item.label);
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
			if (item.role === "text" || item.role === "button") {
				if (element.textContent !== item.label) element.textContent = item.label;
			} else {
				element.setAttribute("aria-label", item.label);
				if (item.role === "textbox") element.textContent = item.value ?? "";
			}
			if (item.role === "button" || item.role === "textbox") {
				element.setAttribute("aria-disabled", String(item.disabled));
				if (element instanceof HTMLButtonElement) element.disabled = item.disabled;
				if (item.role === "button" && item.focused && !item.disabled) focused = element;
			}
			if (before !== element) this.root.insertBefore(element, before);
			before = element.nextElementSibling;
		}
		for (const [key, element] of this.elements) {
			if (!next.has(key)) element.remove();
		}
		this.elements = next;
		if (focused && focused !== document.activeElement && document.hasFocus()) {
			focused.focus({ preventScroll: true });
		}
	}
}
