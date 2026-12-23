/**
 * フォントの指定を番号で管理し、文字の幅と高さを計測する。
 *
 * 主な機能
 * - CSS の font 文字列と番号の対応
 * - 文字列の幅の計測
 * - 行の高さの元になる ascent と descent の計測
 */

/** フォントの一覧と、計測用の描画対象。 */
export class Fonts {
	/** 計測用の描画対象を作る。画面には出さない。 */
	constructor() {
		const context = document.createElement("canvas").getContext("2d");
		if (!context) {
			throw new Error("このブラウザでは Canvas 2D を使えません");
		}
		this.context = context;
		/** @type {string[]} */
		this.list = [];
	}

	/**
	 * フォントの指定を登録する。同じ指定を二度登録しないのは Rust 側の役割。
	 *
	 * @param {string} font CSS の font
	 * @returns {number} 番号
	 */
	register(font) {
		return this.list.push(font) - 1;
	}

	/**
	 * 文字列の幅を測る。
	 *
	 * @param {number} id フォントの番号
	 * @param {string} text 文字列
	 * @param {number} letterSpacing 字間
	 * @returns {number} 幅
	 */
	width(id, text, letterSpacing) {
		this.context.font = this.list[id];
		this.context.letterSpacing = `${letterSpacing}px`;
		return this.context.measureText(text).width;
	}

	/**
	 * フォントの基線より上の高さを返す。
	 *
	 * @param {number} id フォントの番号
	 * @returns {number} 高さ
	 */
	ascent(id) {
		this.context.font = this.list[id];
		return this.context.measureText("x").fontBoundingBoxAscent;
	}

	/**
	 * フォントの基線より下の深さを返す。
	 *
	 * @param {number} id フォントの番号
	 * @returns {number} 深さ
	 */
	descent(id) {
		this.context.font = this.list[id];
		return this.context.measureText("x").fontBoundingBoxDescent;
	}
}
